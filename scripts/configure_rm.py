import sys
import os
import glob

# Determine paths relative to this script
# Layout:
#   project_root/
#     squelch/
#       scripts/       <-- this script
#     RepeatMasker/
#     rmblast-x.y.z/

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
SQUELCH_ROOT = os.path.dirname(SCRIPT_DIR) # root/
PROJECT_ROOT = SQUELCH_ROOT # flatten structure means project root is same as squelch root

REPEATMASKER_CONFIG = os.path.join(PROJECT_ROOT, "RepeatMasker/RepeatMaskerConfig.pm")

# Find RMBlast directory
rmblast_candidates = glob.glob(os.path.join(PROJECT_ROOT, "rmblast-*"))
rmblast_bin = None
if rmblast_candidates:
    # Pick the first one, or maybe the one with the highest version number if I were fancy.
    # For now, just taking the first one found is a reasonable heuristic if only one is installed.
    # Otherwise, prioritize one that looks like a version.
    rmblast_dir = sorted(rmblast_candidates)[-1] # extensive sorting might be overkill, but consistent
    rmblast_bin = os.path.join(rmblast_dir, "bin")

if not rmblast_bin or not os.path.exists(rmblast_bin):
    print(f"Warning: Could not find rmblast directory in {PROJECT_ROOT}")
    # Fallback or exit? For now, let's just warn and maybe use a placeholder or fail.
    # But for the purpose of 'configure', we probably want to inject a valid path if possible.
    # If not found, we might just leave it or set it to 'RMBLAST_PATH_NOT_FOUND' to make it obvious.
    rmblast_bin = "/usr/local/bin" # Default fallback? Or maybe just don't replace?
    print(f"Defaulting RMBlast bin to: {rmblast_bin}")
else:
    print(f"Found RMBlast bin at: {rmblast_bin}")

TRF_BIN = os.path.join(SQUELCH_ROOT, "bin/trf") # This is where install_dependencies.sh puts it (squelch/bin)
# My logic: SQUELCH_ROOT/bin/trf -> squelch/bin/trf. Correct.

print(f"Config file: {REPEATMASKER_CONFIG}")
print(f"RMBlast bin: {rmblast_bin}")
print(f"TRF bin:     {TRF_BIN}")

if not os.path.exists(REPEATMASKER_CONFIG):
    print(f"Error: Config file not found at {REPEATMASKER_CONFIG}")
    sys.exit(1)

with open(REPEATMASKER_CONFIG, "r") as f:
    lines = f.readlines()

new_lines = []
in_rmblast = False
in_trf = False
in_default = False

print("Processing...")
for line in lines:
    # Check for keys
    if "'RMBLAST_DIR' => {" in line:
        in_rmblast = True
        print("Found RMBLAST_DIR")
    elif "'TRF_PRGM' => {" in line:
        in_trf = True
        print("Found TRF_PRGM")
    elif "'DEFAULT_SEARCH_ENGINE' => {" in line:
        in_default = True
        print("Found DEFAULT_SEARCH_ENGINE")
    elif "=> {" in line: 
        # Encounters another key, reset
        in_rmblast = False
        in_trf = False
        in_default = False

    # Replace specific values
    if in_rmblast and "'value' =>" in line:
        # Match 'value' => '...' or 'value' => ''
        # We want to force set it.
        # The original script only replaced if it was empty ("''"). 
        # But if we are re-running, we might want to update it.
        # Let's start with the original behavior of replacing '', but maybe we should be more aggressive?
        # The user's request is "update the scripts to be more likely to work for other users". 
        # If I pull this repo, I might have random paths in there. I should probably overwrite whatever is there.
        # But parsing perl config lines robustly is annoying.
        # Minimal change: replace whatever string literal is there with the new path.
        # However, the previous script strictly looked for "'value' => ''".
        # Let's stick to replacing the value, assuming it might be set or empty.
        # Regex replacement would be safer, but let's just construct the line anew if we are confident.
        # The line is usually:            'value' => '/path/to/thing',
        print(f"Configuring RMBlast path to {rmblast_bin}...")
        # indentation
        indent = line.split("'value'")[0]
        line = f"{indent}'value' => '{rmblast_bin}',\n"
        in_rmblast = False
    
    if in_trf and "'value' =>" in line:
        print(f"Configuring TRF path to {TRF_BIN}...")
        indent = line.split("'value'")[0]
        line = f"{indent}'value' => '{TRF_BIN}',\n"
        in_trf = False
        
    if in_default and "'value' =>" in line:
        print("Configuring Default Engine to rmblast...")
        indent = line.split("'value'")[0]
        line = f"{indent}'value' => 'rmblast',\n"
        in_default = False
        
    new_lines.append(line)

with open(REPEATMASKER_CONFIG, "w") as f:
    f.writelines(new_lines)
print("Done.")

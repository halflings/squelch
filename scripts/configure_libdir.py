import sys
import os

# Determine paths relative to this script
SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))
SQUELCH_ROOT = os.path.dirname(SCRIPT_DIR) # root/
PROJECT_ROOT = SQUELCH_ROOT # flatten structure means project root is same as squelch root

REPEATMASKER_CONFIG = os.path.join(PROJECT_ROOT, "RepeatMasker/RepeatMaskerConfig.pm")
LIBRARIES_DIR = os.path.join(PROJECT_ROOT, "RepeatMasker/Libraries")

print(f"Config file:   {REPEATMASKER_CONFIG}")
print(f"Libraries dir: {LIBRARIES_DIR}")

if not os.path.exists(REPEATMASKER_CONFIG):
    print(f"Error: Config file not found at {REPEATMASKER_CONFIG}")
    sys.exit(1)

if not os.path.exists(LIBRARIES_DIR):
    print(f"Warning: Libraries dir not found at {LIBRARIES_DIR}")

with open(REPEATMASKER_CONFIG, "r") as f:
    lines = f.readlines()

new_lines = []
in_libdir = False

print("Processing...")
for line in lines:
    if "'LIBDIR' => {" in line:
        in_libdir = True
        print("Found LIBDIR")
    elif "=> {" in line: 
        in_libdir = False

    if in_libdir and "'value' =>" in line:
        print(f"Configuring LIBDIR path to {LIBRARIES_DIR}...")
        indent = line.split("'value'")[0]
        line = f"{indent}'value' => '{LIBRARIES_DIR}',\n"
        in_libdir = False
        
    new_lines.append(line)

with open(REPEATMASKER_CONFIG, "w") as f:
    f.writelines(new_lines)
print("Done.")

import subprocess
import time
import os
import shutil
import glob
import statistics
from pathlib import Path

# Config based on script location
SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__)) # squelch/scripts
SQUELCH_ROOT = os.path.dirname(SCRIPT_DIR) # root/
PROJECT_ROOT = SQUELCH_ROOT # flatten structure means project root is same as squelch root

# Use RELEASE binary for benchmarking
SQUELCH_BIN = os.path.join(SQUELCH_ROOT, "target/release/squelch")
REPEATMASKER_BIN = os.path.join(PROJECT_ROOT, "RepeatMasker/RepeatMasker")

# Find RMBlast directory dynamically (if exists)
rmblast_candidates = glob.glob(os.path.join(PROJECT_ROOT, "rmblast-*"))
rmblast_path = ""
if rmblast_candidates:
     # Use the latest one found
    rmblast_dir = sorted(rmblast_candidates)[-1]
    rmblast_path = os.path.join(rmblast_dir, "bin")

# Environment
ENV = os.environ.copy()
# Add BLAST and TRF to PATH
# Search paths: 
# 1. squelch/bin (for trf, blastn installed by script)
# 2. Project Root (for legacy trf)
# 3. rmblast bin in Project Root (for RepeatMasker dependencies)
paths = [
    os.path.join(SQUELCH_ROOT, "bin"), # Priority 1
    PROJECT_ROOT, # Priority 2
    rmblast_path, # Priority 3 (if found)
    ENV.get('PATH', '')
]
# Filter out empty paths
paths = [p for p in paths if p]
ENV["PATH"] = ":".join(paths)

def run_cmd(cmd, cwd=None):
    # print(f"Running: {' '.join(cmd)}")
    start = time.time()
    try:
        subprocess.check_call(cmd, env=ENV, cwd=cwd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    except subprocess.CalledProcessError as e:
        print(f"Error running command: {e}")
        return None
    end = time.time()
    return end - start

def parse_out_file(path):
    hits = []
    if not os.path.exists(path):
        return hits
    with open(path) as f:
        for line in f:
            line = line.strip()
            if not line or line.startswith("SW") or line.startswith("score"):
                continue
            parts = line.split()
            if len(parts) < 10:
                continue
            try:
                score = int(parts[0])
                query = parts[4]
                qstart = int(parts[5])
                qend = int(parts[6])
                # Skip strand at index 8
                target = parts[9]
                target_class = parts[10]
                hits.append({
                    "score": score,
                    "query": query,
                    "start": qstart,
                    "end": qend,
                    "target": target,
                    "class": target_class
                })
            except (ValueError, IndexError):
                continue
    return hits
# Test Cases Configuration
TEST_CASES = [
    {
        "name": "Alu Ya5 Test",
        "input": "tests/test_input/test_input.fa",
        "lib": "tests/libraries/alu.fa",
        "sq_out_name": "test_input.out",
        "rm_out_name": "test_input.fa.out",
        "label": "AluYa5"
    },
    {
        "name": "Simple Repeat Test (RM Reference)",
        "input": "tests/small-1/small-1.fa",
        "lib": "tests/libraries/alu.fa", 
        "sq_out_name": "small-1.out",
        "rm_out_name": "small-1.fa.out", 
        "label": "(AC)n"
    },
    {
        "name": "Manual Debug Query",
        "input": "tests/manual/debug_query.fa",
        "lib": "tests/libraries/alu.fa",
        "sq_out_name": "debug_query.out",
        "rm_out_name": "debug_query.fa.out",
        "label": "Alu" # Generic label guess
    }
]

def benchmark(cmd, iterations=5):
    times = []
    print(f"  Running {iterations} iterations...", end="", flush=True)
    for i in range(iterations):
        t = run_cmd(cmd)
        if t is not None:
             times.append(t)
             print(f" {t:.3f}s", end="", flush=True)
        else:
            print(" (Failed)", end="", flush=True)
    print("")
    if not times:
        return 0.0
    return statistics.mean(times)

def main():
    print("=== Squelch Benchmark vs RepeatMasker ===")
    
    # Check if Release binary exists
    if not os.path.exists(SQUELCH_BIN):
         print(f"Error: Release binary not found at {SQUELCH_BIN}. Did you invoke 'cargo build --release'?")
         return

    for test in TEST_CASES:
        print(f"\n>>>> Test Case: {test['name']} <<<<")
        
        # 1. Setup Dirs
        base_tmp = "/tmp/squelch_comparison"
        if not os.path.exists(base_tmp):
            os.makedirs(base_tmp)
            
        prefix = test['name'].split()[0].lower()
        sq_out_dir = os.path.join(base_tmp, f"out_sq_{prefix}")
        rm_out_dir = os.path.join(base_tmp, f"out_rm_{prefix}")
        
        for d in [sq_out_dir, rm_out_dir]:
            if os.path.exists(d): shutil.rmtree(d)
            os.makedirs(d)

        abs_input = os.path.join(PROJECT_ROOT, test["input"])
        abs_lib = os.path.join(PROJECT_ROOT, test["lib"])

        # 2. Benchmark Squelch
        print("--- Squelch (Release) ---")
        sq_cmd = [SQUELCH_BIN, abs_input, "--lib", abs_lib, "--dir", sq_out_dir]
        sq_avg = benchmark(sq_cmd)
        print(f"  Average Time: {sq_avg:.4f}s")
        
        # 3. Benchmark RepeatMasker
        print("--- RepeatMasker ---")
        rm_avg = 0.0
        if os.path.exists(REPEATMASKER_BIN):
            rm_cmd = [REPEATMASKER_BIN, "-lib", abs_lib, "-dir", rm_out_dir, "-engine", "rmblast", abs_input]
            rm_avg = benchmark(rm_cmd)
            print(f"  Average Time: {rm_avg:.4f}s")
        else:
            print(f"  Result: Skipped (RepeatMasker binary not found at {REPEATMASKER_BIN})")
            # If RM is skipped, we can't do accuracy check vs RM output, but we can check if Squelch output exists
            if not os.path.exists(os.path.join(sq_out_dir, test["sq_out_name"])):
                 print("  Verdict: FAIL (Squelch produced no output)")
            else:
                 print("  Verdict: PASS (Squelch ran successfully)")

        # 4. Compare
        if sq_avg > 0 and rm_avg > 0:
            speedup = rm_avg / sq_avg
            print(f"\n  Speedup: {speedup:.2f}x")
            
            # Accuracy Check (only if both ran)
            sq_hits = parse_out_file(os.path.join(sq_out_dir, test["sq_out_name"]))
            rm_hits = parse_out_file(os.path.join(rm_out_dir, test["rm_out_name"]))
            
            if sq_hits and rm_hits:
                label = test["label"]
                sq_matches = [h for h in sq_hits if label in str(h.get("target", "")) or label in str(h.get("class", ""))]
                rm_matches = [h for h in rm_hits if label in str(h.get("target", "")) or label in str(h.get("class", ""))]

                if sq_matches and rm_matches:
                    sq_h = sq_matches[0]
                    rm_h = rm_matches[0]
                    overlap = max(0, min(sq_h['end'], rm_h['end']) - max(sq_h['start'], rm_h['start']))
                    print(f"  Accuracy Check on '{label}': Overlap {overlap} bp")
                else:
                    print(f"  Accuracy Check: Could not find '{label}' in both outputs.")

    print("\n--- Benchmark Complete ---")

if __name__ == "__main__":
    main()

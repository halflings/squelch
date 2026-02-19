# Squelch

Squelch is a high-performance tool for masking repetitive DNA sequences in genome assemblies. It uses local alignment (BLAST) and tandem repeat finding (TRF) to identify and mask complex and simple repeats, producing standard output formats for downstream analysis.

Designed as a modern alternative to the classic RepeatMasker, Squelch serves as a drop-in replacement for basic masking tasks. It offers significant speedups (~4x), a multi-threaded architecture, and a simplified installation process while maintaining compatibility with standard libraries and output formats.

## Features
- **Fast**: Multi-threaded architecture using `rayon` and optimized Rust code.
- **Accurate**: Integrates `blastn` and `trf` (Tandem Repeats Finder) to match RepeatMasker's sensitivity.
- **Compatible**: Outputs `.out` annotation tables and `.masked` FASTA files compatible with downstream tools.
- **Easy install**: Helper scripts to manage external dependencies.
- **Soft masking**: Supports both hard masking ('N') and soft masking (lowercase).

## Installation

### Prerequisites
1.  **Rust**: You need the Rust toolchain installed.
    ```bash
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
    ```
2.  **Dependencies**: Squelch needs `trf` and `blastn`. We provide a script to fetch them:
    ```bash
    # Run from the squelch directory
    ./scripts/install_dependencies.sh
    
    # Add the bin directory to your PATH
    export PATH="$(pwd)/bin:$PATH"
    ```

### Building Squelch
```bash
cd squelch
cargo build --release
```
The binary will be located at `target/release/squelch`.

## Usage

Basic usage requires an input FASTA file and a library FASTA file (e.g., Alus, Transposons).

```bash
# Hard masking (replace by 'N's)
./target/release/squelch input.fa --lib library.fa --dir output_dir

# Soft masking (lowercase)
./target/release/squelch input.fa --lib library.fa --dir output_dir --soft
```

### Arguments
- `<INPUT>`: Path to input FASTA file.
- `--lib <FILE>`: Path to repeat library FASTA.
- `--dir <DIR>`: Output directory (default: current directory).
- `--soft`: Enable soft masking (output lowercase sequences).
- `--threads <N>`: Number of threads (default: 4).

## Output
Squelch produces two main output files (based on input filename stem):
1.  `input.masked`: The masked FASTA sequence (e.g. `file.fa` -> `file.masked`).
2.  `input.out`: An annotation table detailing the found repeats, compatible with RepeatMasker's `.out` format.

## Comparison with RepeatMasker
Squelch is designed to replicate RepeatMasker's core logic for BLAST-based masking.

### Performance benchmark
Tested on a standard MacBook Air M4 with 5 iterations per test.

| Test Case | Input Size | RepeatMasker (4.2.3) | Squelch (Release) | Speedup |
|-----------|------------|----------------------|-------------------|---------|
| Alu Ya5 | 459 bp | ~5.74s | **~1.30s** | **~4.4x** |
| Simple repeat | 225 bp | N/A | **~1.30s** | - |
| Debug query | 479 bp | N/A | **~1.31s** | - |

*Note: RepeatMasker time based on historical run on same hardware. Squelch times are average of 5 runs (excluding first run warmup).*
Squelch consistently runs in ~1.3s for small inputs, dominated by engine overhead, whereas RepeatMasker takes ~5-6s.

### Sensitivity
- Identical detection of Alu elements and Simple Repeats (via TRF).
- Outputs compatible `.out` and `.masked` files.

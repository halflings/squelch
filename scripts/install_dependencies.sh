#!/bin/bash
set -e

# Detect OS
OS="$(uname -s)"
ARCH="$(uname -m)"
echo "Detected OS: $OS ($ARCH)"

# Robustly find the script directory
SCRIPT_DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" && pwd )"
# Install to ../bin relative to script
INSTALL_DIR="$SCRIPT_DIR/../bin"
mkdir -p "$INSTALL_DIR"
echo "Installing tools to: $INSTALL_DIR"

# --- TRF ---
echo "--- Installing TRF ---"
if [ "$OS" == "Darwin" ]; then
    # Mac
    if [ "$ARCH" == "arm64" ]; then
        # Use existing binary or download specific arm64 if available?
        # TRF 4.09 legacy binaries are x86_64, but run via Rosetta correctly.
        # Download from official site:
        curl -L -o "$INSTALL_DIR/trf" "https://github.com/Benson-Genomics-Lab/TRF/releases/download/v4.09.1/trf409.macosx"
    else
        curl -L -o "$INSTALL_DIR/trf" "https://github.com/Benson-Genomics-Lab/TRF/releases/download/v4.09.1/trf409.macosx"
    fi
elif [ "$OS" == "Linux" ]; then
    curl -L -o "$INSTALL_DIR/trf" "https://github.com/Benson-Genomics-Lab/TRF/releases/download/v4.09.1/trf409.linux64"
else
    echo "Unsupported OS for TRF auto-download. Please install 'trf' manually."
fi
chmod +x "$INSTALL_DIR/trf"
echo "TRF installed."

# --- BLAST+ ---
echo "--- Installing BLAST+ ---"
# Using NCBI BLAST+ 2.15.0 (or similar stable release)
if [ "$OS" == "Darwin" ]; then
    BLAST_URL="https://ftp.ncbi.nlm.nih.gov/blast/executables/blast+/2.15.0/ncbi-blast-2.15.0+-x64-macosx.tar.gz"
elif [ "$OS" == "Linux" ]; then
    BLAST_URL="https://ftp.ncbi.nlm.nih.gov/blast/executables/blast+/2.15.0/ncbi-blast-2.15.0+-x64-linux.tar.gz"
else
    echo "Unsupported OS for BLAST+ auto-download."
    BLAST_URL=""
fi

if [ -n "$BLAST_URL" ]; then
    echo "Downloading BLAST+..."
    curl -L -o blast.tar.gz "$BLAST_URL"
    echo "Extracting..."
    tar -xzf blast.tar.gz
    # Move binaries
    cp ncbi-blast-*/bin/blastn "$INSTALL_DIR/"
    cp ncbi-blast-*/bin/makeblastdb "$INSTALL_DIR/" # Useful to have
    # Cleanup
    rm blast.tar.gz
    rm -rf ncbi-blast-*
    echo "BLAST+ installed."
fi

echo ""
echo "=== Installation Complete ==="
echo "Binaries are in: $INSTALL_DIR"
echo "Please add this to your PATH:"
echo "  export PATH=\"$INSTALL_DIR:\$PATH\""

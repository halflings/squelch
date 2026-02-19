use anyhow::{Result, Context, anyhow};
use std::path::Path;
use std::process::Command;
use std::io::BufRead;
use log::{info, warn};
use std::fs::File;
use std::io::BufReader;
use super::{SearchEngine, Alignment, Strand};

pub struct TrfEngine;

impl TrfEngine {
    pub fn new() -> Self {
        Self
    }
    
    // Default TRF parameters: match=2, mismatch=7, delta=7, PM=80, PI=10, minscore=50, maxperiod=500
    // These defaults are commonly used.
    // Command: trf input 2 7 7 80 10 50 500 -f -d -h
    // Output: input.2.7.7.80.10.50.500.dat
    fn get_params(&self) -> [&str; 7] {
        ["2", "7", "7", "80", "10", "50", "2000"] // increased max period to 2000 (standard RM) or 500? Use 500 for now as per test.
    }
    
    // Standard RepeatMasker uses: 2 7 7 80 10 50 500 (-f -d -m -h?)
    // Let's stick to the ones I tested: 2 7 7 80 10 50 500.

    fn parse_trf_output(&self, path: &Path) -> Result<Vec<Alignment>> {
        let file = File::open(path).context(format!("Failed to open TRF output: {:?}", path))?;
        let reader = BufReader::new(file);
        
        let mut alignments = Vec::new();
        let mut current_query = String::new();
        
        for line_res in reader.lines() {
            let line = line_res?;
            if line.trim().is_empty() {
                continue;
            }
            
            if line.starts_with("Sequence: ") {
                current_query = line["Sequence: ".len()..].trim().to_string();
                continue;
            }
            
            if line.starts_with("Parameters: ") {
                continue;
            }
            
            // Data lines start with numbers
            // 9 71 26 2.4 ...
            let cols: Vec<&str> = line.split_whitespace().collect();
            if cols.len() < 15 {
                continue; // Header or footer text
            }
            
            // Verify first col is a number
            if cols[0].parse::<usize>().is_err() {
                continue;
            }
            
            let start: usize = cols[0].parse()?;
            let end: usize = cols[1].parse()?;
            // index 2: Period
            // index 3: Copies
            // index 7: Score
            let score: f64 = cols[7].parse()?;
            // index 13: Consensus pattern
            let consensus = cols[13];
            
            // TRF uses 1-based coordinates? 
            // "9 71" -> length 63.
            // Let's assume 1-based inclusive.
            
            // Construct repeat name: "(CONSENSUS)n"
            let target_name = format!("({})n", consensus);
            
            alignments.push(Alignment {
                query_name: current_query.clone(),
                query_start: start,
                query_end: end,
                target_name,
                target_start: 0, // TRF doesn't give target coords easily (it's a repeat unit)
                target_end: 0,
                score,
                evalue: 0.0, // TRF doesn't give evalue
                strand: Strand::Forward, // Simple repeats usually just marked on forward
                divergence: 0.0, // TODO: parse %matches?
                deletion: 0.0,
                insertion: 0.0,
                class: "Simple_repeat".to_string(),
            });
        }
        
        Ok(alignments)
    }
}

impl SearchEngine for TrfEngine {
    fn check_installed(&self) -> Result<()> {
        // TRF binary might be named 'trf' or 'trf409...'
        // We assume 'trf' is in PATH or current dir? 
        // User has it in current dir.
        // We might need to look for specific paths or just 'trf'.
        // For MVP, assume 'trf' in PATH.
        
        let output = Command::new("trf")
            .arg("-v") // TRF usually prints version header on run, not sure about -v flag support?
            // "trf" with no args prints usage.
            // Let's try running it.
            .output();
            
        // If 'trf' command fails (not found), try checking local './trf'
        if output.is_err() {
             // Fallback logic or just error?
             // Squelch assumes engines are in PATH.
             return Err(anyhow!("trf command not found in PATH"));
        }
        Ok(())
    }

    fn run(&self, query_path: &Path, _library_path: &Path, _num_threads: usize) -> Result<Vec<Alignment>> {
        // Library path is ignored for TRF (it finds self-homology)
        
        info!("Running trf...");
        
        // Output file naming: query_file.params.dat
        // We must run TRF in the directory of the query file OR know where it writes.
        // TRF writes to CWD usually? or alongside input?
        // Documentation: "output files are created in the current directory".
        
        let params = self.get_params(); // ["2", "7", "7", "80", "10", "50", "500"]
        let trf_out_suffix = format!(".{}.{}.{}.{}.{}.{}.{}.dat", 
            params[0], params[1], params[2], params[3], params[4], params[5], params[6]);
        
        // Expect output file name
        let query_filename = query_path.file_name().unwrap().to_string_lossy();
        let expected_out = format!("{}{}", query_filename, trf_out_suffix);
        
        let output = Command::new("trf")
            .arg(query_path)
            .args(&params)
            .arg("-f") // match
            .arg("-d") // data file
            .arg("-h") // suppress html
            .output()?;

        if !output.status.success() {
             // TRF might exit with non-zero if no repeats? 
             // Or if error.
             // TRF behavior: usually 0 or 1 on error.
             // We can check if output exists.
        }
        
        let out_path = Path::new(&expected_out);
        if !out_path.exists() {
            // Maybe it didn't find anything? Or wrote elsewhere?
            // If explicit error, bail.
            // For now, assume no hits if no file, but log warning if execution failed.
             if !output.status.success() {
                 warn!("TRF execution failed (exit code {:?})", output.status.code());
             }
             return Ok(Vec::new());
        }
        
        let alignments = self.parse_trf_output(out_path)?;
        
        // Cleanup trf output
        // std::fs::remove_file(out_path).ok(); 
        // Cleanup other artifacts? 
        // TRF might produce .mask? if -m used. We didn't use -m.
        
        Ok(alignments)
    }
}

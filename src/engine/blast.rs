use anyhow::{Result, Context, anyhow};
use std::path::Path;
use std::process::Command;
use std::io::BufRead;
use log::info;
use super::{SearchEngine, Alignment, Strand};

pub struct BlastEngine;

impl BlastEngine {
    pub fn new() -> Self {
        Self
    }

    fn parse_blast_output(&self, output: &[u8]) -> Result<Vec<Alignment>> {
        let mut alignments = Vec::new();
        let reader = std::io::BufReader::new(output);

        for line in reader.lines() {
            let line = line?;
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() < 12 {
                continue;
            }

            let query_name = cols[0].to_string();
            let target_name = cols[1].to_string();
            let pident: f64 = cols[2].parse().unwrap_or(0.0);
            let _length: usize = cols[3].parse().unwrap_or(0);
            let _mismatch: usize = cols[4].parse().unwrap_or(0);
            let _gapopen: usize = cols[5].parse().unwrap_or(0);
            let qstart: usize = cols[6].parse().unwrap_or(0);
            let qend: usize = cols[7].parse().unwrap_or(0);
            let sstart: usize = cols[8].parse().unwrap_or(0);
            let send: usize = cols[9].parse().unwrap_or(0);
            let evalue: f64 = cols[10].parse().unwrap_or(0.0);
            let bitscore: f64 = cols[11].parse().unwrap_or(0.0);

            let strand = if sstart < send { Strand::Forward } else { Strand::Reverse };
            let (target_start, target_end) = if sstart < send { (sstart, send) } else { (send, sstart) };

            let (norm_start, norm_end) = if qstart <= qend {
                (qstart, qend)
            } else {
                (qend, qstart)
            };

            // Parse Class/Family
            let (clean_target_name, class) = if let Some(idx) = target_name.find('#') {
                (target_name[..idx].to_string(), target_name[idx+1..].to_string())
            } else {
                (target_name, "Unk".to_string())
            };

            alignments.push(Alignment {
                query_name,
                query_start: norm_start,
                query_end: norm_end,
                target_name: clean_target_name,
                target_start,
                target_end,
                score: bitscore,
                evalue,
                strand,
                divergence: 100.0 - pident,
                deletion: 0.0, 
                insertion: 0.0,
                class,
            });
        }
        Ok(alignments)
    }
}

impl SearchEngine for BlastEngine {
    fn check_installed(&self) -> Result<()> {
        let output = Command::new("blastn")
            .arg("-version")
            .output()
            .context("Failed to execute blastn. Is it installed and in your PATH?")
            .map_err(|e| {
                info!("PATH: {:?}", std::env::var("PATH"));
                e
            })?;
        
        if !output.status.success() {
            return Err(anyhow!("blastn command failed"));
        }
        Ok(())
    }

    fn run(&self, query_path: &Path, library_path: &Path, num_threads: usize) -> Result<Vec<Alignment>> {
        info!("Running blastn...");
        let output = Command::new("blastn")
            .arg("-query")
            .arg(query_path)
            .arg("-subject")
            .arg(library_path)
            .arg("-outfmt")
            .arg("6")
            .arg("-num_threads")
            .arg(num_threads.to_string())
            .arg("-task")
            .arg("blastn")
            .output()?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow!("blastn search failed: {}", stderr));
        }

        self.parse_blast_output(&output.stdout)
    }
}

use anyhow::{Result, Context};
use bio::io::fasta::{self, FastaRead};
use std::path::Path;

use std::io::BufReader;
use std::fs::File;

pub struct Batcher {
    reader: fasta::Reader<BufReader<File>>,
}

#[derive(Debug, Clone)]
pub struct SequenceChunk {
    pub id: String,
    pub description: Option<String>,
    pub seq: Vec<u8>,
    // For future: keep track of offset if splitting large chromosomes
    pub global_offset: usize, 
}

impl Batcher {
    pub fn new(path: &Path) -> Result<Self> {
        let reader = fasta::Reader::from_file(path)
            .context("Failed to open input FASTA file")?;
        Ok(Self { reader })
    }

    /// Iterates over sequences.
    /// In a full implementation, this would handle splitting large sequences (e.g. >50kb)
    /// into overlapping chunks. For this MVP, we yield full sequences.
    pub fn next_chunk(&mut self) -> Option<Result<SequenceChunk>> {
        let mut record = fasta::Record::new();
        match self.reader.read(&mut record) {
            Ok(()) => {
                if record.is_empty() {
                    return None;
                }
                Some(Ok(SequenceChunk {
                    id: record.id().to_owned(),
                    description: record.desc().map(|s| s.to_owned()),
                    seq: record.seq().to_vec(),
                    global_offset: 0,
                }))
            }
            Err(e) => Some(Err(anyhow::Error::new(e))),
        }
    }
}

use anyhow::Result;
use std::path::Path;

pub mod blast;
pub mod trf;

pub use blast::BlastEngine;
pub use trf::TrfEngine;

#[derive(Debug, Clone)]
pub struct Alignment {
    pub query_name: String,
    pub query_start: usize,
    pub query_end: usize,
    pub target_name: String,
    pub target_start: usize,
    pub target_end: usize,
    pub score: f64,
    pub evalue: f64,
    pub strand: Strand,
    pub divergence: f64,
    pub deletion: f64,
    pub insertion: f64,
    pub class: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Strand {
    Forward,
    Reverse,
}

impl From<&str> for Strand {
    fn from(s: &str) -> Self {
        match s {
            "minus" | "-" => Strand::Reverse,
            _ => Strand::Forward,
        }
    }
}

pub trait SearchEngine {
    fn check_installed(&self) -> Result<()>;
    fn run(&self, query_path: &Path, library_path: &Path, num_threads: usize) -> Result<Vec<Alignment>>;
}

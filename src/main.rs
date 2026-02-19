use clap::Parser;
use std::path::PathBuf;
use std::fs::File;
use std::io::{BufWriter, Write};
use anyhow::{Context, Result};
use log::{info, error};

mod engine;
mod batch;
mod process;
mod mask;

use engine::{SearchEngine, BlastEngine};
use batch::Batcher;
use process::process_alignments;
use mask::Masker;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Input sequence file (FASTA)
    #[arg(value_name = "FILE")]
    input: PathBuf,

    /// Library file (FASTA for BLAST, HMM for HMMER)
    #[arg(short, long, value_name = "FILE")]
    lib: PathBuf,

    /// Search engine to use
    #[arg(short, long, value_enum, default_value_t = EngineType::Blast)]
    engine: EngineType,

    /// Output directory. Defaults to input file's directory.
    #[arg(short, long)]
    dir: Option<PathBuf>,

    /// Number of threads
    #[arg(short, long, default_value_t = 4)]
    threads: usize,

    /// Use soft masking (lowercase) instead of hard masking (N)
    #[arg(long)]
    soft: bool,
}

#[derive(clap::ValueEnum, Clone, Debug)]
enum EngineType {
    Blast,
    Hmmer,
}

fn main() -> Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let args = Args::parse();

    info!("Starting Squelch...");
    info!("Input: {:?}", args.input);

    // 1. Setup Engines
    let engine: Box<dyn SearchEngine> = match args.engine {
        EngineType::Blast => Box::new(BlastEngine::new()),
        EngineType::Hmmer => {
            error!("HMMER support not yet implemented in this MVP. Use BLAST.");
            std::process::exit(1);
        },
    };
    let trf_engine = engine::TrfEngine::new();

    engine.check_installed().context("Engine check failed")?;
    trf_engine.check_installed().context("TRF check failed")?;

    // 2. Setup Output
    // Default to input directory if not specified
    let out_dir = match args.dir {
        Some(d) => d,
        None => args.input.parent().unwrap_or(&PathBuf::from(".")).to_path_buf(),
    };
    std::fs::create_dir_all(&out_dir)?;

    let input_stem = args.input.file_stem().unwrap().to_str().unwrap();
    let out_tbl_path = out_dir.join(format!("{}.out", input_stem));
    let out_masked_path = out_dir.join(format!("{}.masked", input_stem));

    let mut tbl_writer = BufWriter::new(File::create(&out_tbl_path)?);
    let mut masked_writer = BufWriter::new(File::create(&out_masked_path)?); // Not used yet for output beyond writing

    // Write Table Header
    writeln!(tbl_writer, "   SW   perc perc perc  query          position in query     matching       repeat         position in repeat")?;
    writeln!(tbl_writer, "score   div. del. ins.  sequence       begin   end    (left) repeat         class/family   begin   end    (left)  ID")?;
    writeln!(tbl_writer, "")?;

    // 3. Process Sequences
    // TODO: Parallelize better. Currently engine.run blocks.
    // If we use rayon bridge, we need to clone engines or wrap in Arc.
    // SearchEngine is Sync? Yes (BlastEngine/TrfEngine are unit structs).
    // Batches are sequential for now in this MVP loop (single main thread logic but can be parallelized).
    // The previous code had parallel structure? No, simple while loop.
    let mut batcher = Batcher::new(&args.input)?;

    while let Some(chunk_res) = batcher.next_chunk() {
        let chunk = chunk_res?;
        if chunk.seq.is_empty() { continue; }
        info!("Processing sequence: {} ({} bp)", chunk.id, chunk.seq.len());

        // Create a temporary file for the query chunk
        // Use a unique name if parallel, but here sequential.
        let tmp_path = std::env::temp_dir().join(format!("squelch_query_{}.fa", std::process::id()));
        {
            let mut tmp_file = File::create(&tmp_path)?;
            mask::Masker::write_output(&mut tmp_file, &chunk.id, None, &chunk.seq)?; 
            tmp_file.flush()?;
        }
        
        // Search - BLAST
        let mut all_alignments = engine.run(&tmp_path, &args.lib, args.threads)?;
        info!("Found {} hits from Main Engine", all_alignments.len());
        
        // Search - TRF
        match trf_engine.run(&tmp_path, &args.lib, 1) { // TRF manages its own legacy threading or single
            Ok(trf_hits) => {
                info!("Found {} hits from TRF", trf_hits.len());
                all_alignments.extend(trf_hits);
            },
            Err(e) => {
                error!("TRF failed: {}", e);
                // Continue without TRF hits
            }
        }
        
        // Cleanup temp file
        std::fs::remove_file(&tmp_path).ok();

        // Process (Overlap Resolution)
        let clean_alignments = process_alignments(all_alignments);
        info!("Accepted {} hits after processing", clean_alignments.len());

        // Write Hits to .out
        for aln in &clean_alignments {
            let strand_char = match aln.strand {
                engine::Strand::Forward => "+",
                engine::Strand::Reverse => "C",
            };
            
            writeln!(tbl_writer, "{:<5.0} {:.1} {:.1} {:.1} {:<15} {:<7} {:<7} ({}) {} {:<15} {:<15} {:<7} {:<7} ({})", 
                aln.score, 
                aln.divergence, aln.deletion, aln.insertion,
                aln.query_name, 
                aln.query_start, 
                aln.query_end, 
                chunk.seq.len() as isize - aln.query_end as isize,
                strand_char,
                aln.target_name,
                aln.class,
                aln.target_start, aln.target_end, 0
            )?;
        }
        
        // Output masked sequence to file?
        // Squelch writes .masked file.
        // We need to write ONE .masked file.
        // If we process chunks, we usually append.
        // Here we are creating `masked_writer` at start.
        // We calculate masked seq and write it.
        let masked_seq = Masker::mask_sequence(&chunk.seq, &clean_alignments, !args.soft);
        Masker::write_output(&mut masked_writer, &chunk.id, chunk.description.as_deref(), &masked_seq)?;
    }

    info!("Done. Outputs written to:");
    info!("  {}", out_tbl_path.display());
    info!("  {}", out_masked_path.display());

    Ok(())
}

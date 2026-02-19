use crate::engine::Alignment;
use std::io::Write;
use anyhow::Result;

pub struct Masker;

impl Masker {
    /// Mask the sequence based on alignments.
    /// Defaulting to hard masking ('N') for this MVP, or could do lowercase.
    /// RepeatMasker usually does 'N' by default, or lowercase with -xsmall.
    pub fn mask_sequence(
        seq: &[u8], 
        alignments: &[Alignment], 
        hard_mask: bool
    ) -> Vec<u8> {
        let mut masked_seq = seq.to_vec();
        
        for aln in alignments {
            let start = aln.query_start.saturating_sub(1); // 1-based alignment to 0-based index? 
            // BLAST output is 1-based.
            let end = aln.query_end; // inclusive 1-based
            
            // Bounds check
            let start = start.min(masked_seq.len());
            let end = end.min(masked_seq.len());
            
            for i in start..end {
                if hard_mask {
                    masked_seq[i] = b'N';
                } else {
                    masked_seq[i] = u8::to_ascii_lowercase(&masked_seq[i]);
                }
            }
        }
        masked_seq
    }

    pub fn write_output(
        writer: &mut dyn Write, 
        id: &str, 
        desc: Option<&str>, 
        seq: &[u8]
    ) -> Result<()> {
        let header = match desc {
            Some(d) => format!("{} {}", id, d),
            None => id.to_string(),
        };
        // Manual fasta writing or use bio-rs writer
        // Let's use simple manual writing to match typical output style
        writeln!(writer, ">{}", header)?;
        
        // Wrap lines at 80 chars
        for chunk in seq.chunks(50) {
            writeln!(writer, "{}", std::str::from_utf8(chunk)?)?;
        }
        Ok(())
    }
}

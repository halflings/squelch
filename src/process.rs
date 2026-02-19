use crate::engine::Alignment;

/// Resolves overlaps between alignments using a greedy strategy based on score.
/// This mimics the core "ProcessRepeats" logic where higher-scoring matches
/// claim the sequence territory, suppressing lower-scoring overlapping matches.
pub fn process_alignments(mut alignments: Vec<Alignment>) -> Vec<Alignment> {
    // 1. Sort by score descending.
    // RepeatMasker uses a more complex Smith-Waterman adjusted score, 
    // but for BLAST bitscore is a good proxy.
    alignments.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());

    let mut accepted: Vec<Alignment> = Vec::new();
    // A simplified way to track covered bases: a boolean vector for the sequence?
    // Problem: We don't know the exact sequence length easily here.
    // Better: IntervalSet.
    
    // For MVP efficiency: just check against already accepted intervals.
    
    for cand in alignments {
        if !is_significantly_overlapped(&cand, &accepted) {
            accepted.push(cand);
        }
    }
    
    // Sort by position for output
    accepted.sort_by_key(|a| a.query_start);
    accepted
}

/// Checks if the candidate alignment is "significantly" covered by already accepted alignments.
/// "Significant" usually means > 80% coverage (RepeatMasker "masklevel").
fn is_significantly_overlapped(candidate: &Alignment, accepted: &[Alignment]) -> bool {
    let cand_len = candidate.query_end - candidate.query_start + 1;
    
    // This is naive O(N^2) but fine for typical repeat densities (~500 hits per chunk).
    // A IntervalTree would be O(N log N).
    
    // To handle fragmented overlaps correctly, we can map the candidate range 
    // and subtract "holes" or just sum up overlap lengths? 
    // Simple sum of overlaps might overcount if accepted hits also overlap each other 
    // (though accepted hits shouldn't overlap much by definition).
    
    // Let's use a simple boolean array representing the candidate's range relative to itself
    // to counting unique covered bases.
    // Offset everything by candidate.query_start.
    
    if cand_len == 0 { return true; }
    let mut mask = vec![false; cand_len];
    
    for acc in accepted {
        // Check intersection
        let start = std::cmp::max(candidate.query_start, acc.query_start);
        let end = std::cmp::min(candidate.query_end, acc.query_end);
        
        if start <= end {
            for i in (start - candidate.query_start)..=(end - candidate.query_start) {
                if i < mask.len() {
                    mask[i] = true;
                }
            }
        }
    }
    
    let covered_count = mask.iter().filter(|&&b| b).count();
    let coverage_pct = (covered_count as f64) / (cand_len as f64);
    
    // Threshold: 80% overlap (MaskLevel 80)
    coverage_pct > 0.80
}

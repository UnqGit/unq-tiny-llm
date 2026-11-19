use std::collections::HashMap;

use rayon::prelude::*;

use crate::{log_info, logger::LoadingBar, tokenizer::{bpe::{training::{build_initial_token_sequence, initial_tokens, optimized::update_sequence}, types::{BpeTokenizer, TokenId}}, preprocessing::preprocess_text}};

type TokenPair = (TokenId, TokenId);
type MergeMap = HashMap<TokenPair, TokenId>;

#[derive(Debug, Clone, Copy)]
struct MinMerge {
    pair: TokenPair,
    new_id: TokenId,
    first_pos: usize,
}

fn find_min_merge(sequence: &[TokenId], len: usize, merge_map: &MergeMap) -> Option<MinMerge> {
    let mut res: Option<MinMerge> = None;
    let seq = &sequence[..len];
    for (i, pair_vec) in seq.windows(2).enumerate() {
        let pair = (pair_vec[0], pair_vec[1]);
        let merge = merge_map.get(&pair);
        if let Some(&merge_id) = merge {
            if res.is_none() || merge_id < res.unwrap().new_id {
                res = Some(MinMerge {pair, new_id: merge_id, first_pos: i});
            }
        }
    }
    res
}

fn encode_sequence(sequence: &mut [TokenId], merge_map: &MergeMap) -> usize {
    let mut len = sequence.len();

    // It is fine to call `find_min_merge` even if it is O(n) because the length of the sequences are generally small
    // so this loop should end quite quickly even if a priority queue would be better on paper
    // but that would require creating a priority queue on each sub sequence of length 1-12 generally speaking.
    while let Some(min_merge) = find_min_merge(sequence, len, merge_map) {
        let MinMerge { pair, new_id, first_pos } = min_merge;
        let (_, seq) = sequence.split_at_mut(first_pos);
        let mut len_seq = len - first_pos;
        update_sequence(pair, new_id, seq, &mut len_seq);
        len = first_pos + len_seq;
    }

    return len;
}

#[allow(unused)]
pub fn encode(
    text: &str,
    tokenizer: &BpeTokenizer,
    log: Option<LoadingBar>,
) -> Vec<TokenId> {
    let can_log = log.is_some();
    if can_log {
        log_info!("Started encoding text using min merge method");
    }
    if can_log {
        log_info!("Total number of merges to perform: {}", tokenizer.merges.len());
    }

    let processed_text = preprocess_text(text);
    let mut initial_tokens = initial_tokens(&processed_text);
    let mut token_sequences = build_initial_token_sequence(&mut initial_tokens);
    let mut lens: Vec<usize> = token_sequences.iter().map(|s| s.len()).collect();

    let merge_map: MergeMap = tokenizer.merges.iter().enumerate().map(|(i, m)| ((m.left, m.right), i + 256)).collect();
    token_sequences.par_iter_mut().zip(lens.par_iter_mut()).for_each(|(sequence, len)| {
        *len = encode_sequence(sequence, &merge_map);
    });
    
    token_sequences.iter()
        .zip(lens.iter())
        .map(|(s, l)| {
            &s[..*l]
        })
        .flat_map(|s| s.iter().copied())
        .collect()
}
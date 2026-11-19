use crate::{log_info, logger::LoadingBar, tokenizer::{
    bpe::{
        training::{
            build_initial_token_sequence, initial_tokens, optimized::update_sequence,
        }, types::{ BpeTokenizer, TokenId },
    }, preprocessing::preprocess_text,
}};
use rayon::prelude::*;

#[allow(unused)]
pub fn encode(text: &str, tokenizer: &BpeTokenizer, mut log: Option<LoadingBar>) -> Vec<TokenId> {
    let can_log = log.is_some();
    if can_log {
        log_info!("Started encoding text using parallel method");
    }

    if text.is_empty() {
        return Vec::new();
    }
    let content = preprocess_text(text);

    let mut init_tokens = initial_tokens(&content);

    let mut token_sequences = build_initial_token_sequence(&mut init_tokens);
    let mut lens = token_sequences.iter().map(|s|s.len()).collect::<Vec<_>>();

    let merge_seq = &tokenizer.merges;
    let merges_len = merge_seq.len();

    if can_log {
        log_info!("Total number of merges to perform: {merges_len}");
    }

    for (i, &merge) in merge_seq.iter().enumerate() {
        let merge_pair = (merge.left, merge.right);
        token_sequences.par_iter_mut().zip(lens.par_iter_mut()).for_each(|(sequence, len)| {
            let seq = &mut sequence[..*len];
            update_sequence(merge_pair, i + 256, seq, len);
        });
        if can_log {
            log.as_mut().unwrap().show(i);
        }
    }
    if let Some(bar) = log {
        bar.clear();
    }

    token_sequences.iter().zip(lens.iter())
        .map(|(s, l)| &s[..*l])
        .flat_map(|s| s.iter().copied())
        .collect()
}
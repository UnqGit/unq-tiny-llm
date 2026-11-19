use crate::{
    log_info, logger::LoadingBar, tokenizer::{bpe::{training::{build_initial_token_sequence, initial_tokens, optimized::update_sequence}, types::{BpeTokenizer, TokenId}}, preprocessing::preprocess_text}
};

#[allow(unused)]
pub fn encode(text: &str, tokenizer: &BpeTokenizer, mut log: Option<LoadingBar>) -> Vec<TokenId> {
    let can_log = log.is_some();
    if can_log {
        log_info!("Started encoding text using naive method");
    }
    let normalized_text = preprocess_text(text);
    let mut init_tokens = initial_tokens(&normalized_text);
    let mut token_sequences = build_initial_token_sequence(&mut init_tokens);
    let mut lens = token_sequences.iter().map(|s| s.len()).collect::<Vec<_>>();

    let merge_seq = &tokenizer.merges;
    let merges_len = merge_seq.len();

    if can_log {
        log_info!("Total number of merges to perform: {merges_len}");
    }

    for (i, merge) in merge_seq.iter().enumerate() {
        let pair = (merge.left, merge.right);
        let new_id = i + 256; // 256 accounting for the initial vocab length due to filling up using all byte combinations.

        for (sequence, len) in token_sequences.iter_mut().zip(lens.iter_mut()) {
            let seq = &mut sequence[..*len];
            update_sequence(pair, new_id, seq, len);
        }
        if can_log {
            log.as_mut().unwrap().show(i);
        }
    }
    if let Some(bar) = log {
        bar.clear();
    }
    token_sequences.into_iter()
        .zip(lens.iter())
        .map(|(s, len)| &s[..*len])
        .flat_map(|s| s.iter().copied()).collect()
}
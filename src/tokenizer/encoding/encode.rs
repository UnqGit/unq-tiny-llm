use std::{cmp, fs::File, io::BufWriter, path::Path};

use serde::{Deserialize, Serialize};

use crate::{
    config::Config, loader::load_data, log_error, log_info, log_success, log_warning, logger::LoadingBar, tokenizer::{
        bpe::{
            serialization::load_tokenizer, types::{BpeTokenizer, TokenId},
        },
        encoding::{
            min_merge,
            sequence,
        },
        serialization::save_encoded,
    },
};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
struct DiffToken {
    idx: usize,
    token_impl: TokenId,
    token_naive: TokenId,
}

fn save_difference(impl_seq: &[TokenId], naive_seq: &[TokenId]) -> Option<()> {
    let path = "logs/encoder/difference.json";
    let file = match File::create(path) {
        Ok(handle) => handle,
        Err(err) => {
            log_error!("Could not create/open file `{path}` due to following errors:\n{err}");
            return None;
        },
    };
    let writer = BufWriter::new(file);
    let difference = &impl_seq.iter().zip(naive_seq.iter()).enumerate()
        .filter(|(_,(ti, tn))| ti != tn)
        .map(|(i, (&ti, &tn))| DiffToken { idx: i, token_impl: ti, token_naive: tn })
        .collect::<Vec<_>>();
    match serde_json::to_writer_pretty(writer, difference).map_err(|e|
        {
            log_error!("Could not save difference to file due to error:\n{e}");
        }
    ) {
        Ok(_) => Some(()),
        Err(_) => None,
    }
}

fn check_against_naive(token_seq: &[TokenId], text: &str, tokenizer: &BpeTokenizer) -> bool {
    log_info!("Checking against naive implementation.");
    log_info!("Difference will be saved in logs/encoder/difference.json");
    let naive_seq = sequence::encode(text, tokenizer, Some(LoadingBar::create(tokenizer.merges.len(), 40)));
    if let Err(err) = save_encoded("logs/encoder/impl.json", token_seq) {
        log_error!("{err}");
        return false;
    }
    if let Err(err) = save_encoded("logs/encoder/naive.json", &naive_seq) {
        log_error!("{err}");
        return false;
    }
    save_difference(token_seq, &naive_seq);
    if &naive_seq != token_seq {
        log_error!("Used implementation and naive implementation do not match.");
        return false;
    }
    true
}

pub fn encode_and_save(
    text: &str,
    tokenizer: &BpeTokenizer,
    path: impl AsRef<Path>,
) -> Result<Vec<TokenId>, String> {
    let res = min_merge::encode(text, tokenizer, Some(LoadingBar::create(tokenizer.merges.len(), 40)));
    debug_assert!(check_against_naive(&res, text, tokenizer));
    save_encoded(path, &res)?;
    Ok(res)
}

pub fn run_encoder(config: &Config) {
    log_info!("Loading data for encoding.");
    let data = match load_data(&config.paths.dataset) {
        Ok(data) => data,
        Err(err) => {
            log_error!("{err}");
            return;
        }
    };

    log_info!("Loading tokenizer to encode with.");
    let tokenizer = match load_tokenizer(&config.paths.tokenizer) {
        Ok(tok) => tok,
        Err(err) => {
            log_error!(
                "Could not load the tokenizer from memory from path `{}`: {:?}",
                config.paths.tokenizer.display(),
                err
            );
            return;
        }
    };

    let content = data.contents.join("\n\0\n");
    let error = data.errors.join("\n");

    if !error.is_empty() {
        log_warning!("Error(s) occured during loading data:\n{error}");
    }

    if content.is_empty() {
        log_error!("Could not run encoder with empty dataset.");
        return;
    }

    let content_len = content.len();
    let max_bytes = cmp::min(1000, content_len);
    let boundary = content.floor_char_boundary(max_bytes);
    log_info!(
        "Size of the content: {}\nPreview of the text:\n\n{}...\n",
        content_len,
        &content[..boundary]
    );

    let result = encode_and_save(&content, &tokenizer, &config.paths.encoder);
    match result {
        Err(err) => log_error!("Error occured during tokenization of data:\n{err}"),
        Ok(v) => {
            log_success!("Encoding of text successfully completed and data is succesfully saved.");
            log_info!(
                "Few tokens:\n{:#?}...",
                v.iter().take(15).collect::<Vec<_>>()
            );
            log_info!("Encoded token count: {}", v.len());
        }
    }
}

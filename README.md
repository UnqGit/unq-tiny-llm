# unq-tiny-llm

A from-scratch Byte Pair Encoding (BPE) tokenizer in Rust, built as the first stage of a tiny language model. It trains a tokenizer on your text, encodes a dataset into token IDs and decodes them back.

## Status

| Component | State |
|---|---|
| BPE training, encoding, decoding | Available from the CLI |
| Token embeddings | Early: random initialisation and JSON save/load in the library |
| Model and training loop | Not implemented yet |

## Features

- Byte-level BPE, starting from a 256-token vocabulary.
- NFC Unicode normalisation and regex pre-tokenisation (whitespace, letters, numbers, punctuation).
- Several training implementations for comparison: naive, optimised, change-store, parallel and priority-queue (used by the CLI).
- Sequence, parallel and min-merge encoders (the CLI uses min-merge).
- Debug builds check training and encoding output against naive reference implementations.
- Criterion benchmarks.

## Getting started

You need a recent stable Rust toolchain with 2024 edition support.

```bash
git clone https://github.com/UnqGit/unq-tiny-llm.git
cd unq-tiny-llm
mkdir -p data/training
cargo build --release
```

Put your UTF-8 `.txt` files anywhere under `data/dataset/`. Folders are read recursively, other file types and symlinks are skipped.

## Usage

Run commands from the repository root, since `config/default.toml` is loaded by relative path.

```bash
# 1. Train the tokenizer
cargo run --release -- -tokenizer

# 2. Encode the dataset
cargo run --release -- -encoder

# 3. Decode it back to text
cargo run --release -- -decoder
```

Use `--release` for real datasets. Debug builds also run the slow naive implementations as a check.

### Options

| Command | Option | Meaning |
|---|---|---|
| `-tokenizer` | `--dataset <path>` | Training file or folder |
| | `--vocab-size <n>` | Target vocabulary size |
| | `--min-pair-freq <n>` | Minimum pair frequency to merge |
| | `--save <path>` | Where to write the tokenizer |
| `-encoder` | `--dataset <path>` | File or folder to encode |
| | `--tokenizer <path>` | Tokenizer to use |
| | `--save <path>` | Where to write token IDs |
| `-decoder` | `--encoded <path>` | Token ID file to decode |
| | `--tokenizer <path>` | Tokenizer to use |
| | `--save <path>` | Where to write the output |
| | `--as-bytes` | Save raw bytes without UTF-8 validation |

Example:

```bash
cargo run --release -- -tokenizer --dataset data/dataset/books --vocab-size 5000
```

## Configuration

Defaults live in `config/default.toml`. Command-line options override them for that run.

```toml
[paths]
tokenizer = "data/training/tokenizer.json"
encoder = "data/training/encoder.json"
decoder = "data/training/decoder.txt"
dataset = "data/dataset/"

[tokenizer]
vocab_size = 1000
min_pair_freq = 2

[decoder]
save_as_bytes = false
```

## Benchmarks

```bash
cargo bench --bench bpe_benchmark      # training implementations
cargo bench --bench bpe_fast_bench     # parallel vs priority queue
cargo bench --bench encoder_benchmark  # encoders
cargo bench --bench decoder_benchmark  # decoder
```

Some benchmarks expect particular inputs:

- `encoder_benchmark` needs a trained tokenizer, and both it and `bpe_benchmark` read `data/dataset/books/fiction/game_of_thrones/1 - A Game of Thrones.txt`.
- `decoder_benchmark` needs the tokenizer and encoded file from the steps above.

`plot/bpe.py` plots Criterion results using `pandas`, `seaborn`, `matplotlib` and `numpy`.

## Project layout

```
src/
  cli/         argument parsing and config overrides
  tokenizer/   preprocessing, BPE training, encoding, decoding
  embedding/   embedding table and serialisation
  loader.rs    recursive dataset loading
  logger.rs    coloured logs and progress bar
benches/       Criterion benchmarks
config/        default settings
data/dataset/  file lists and collection scripts
plot/          benchmark plotting
```

## Data

The `book.json` and `songlist.json` files list the texts used during development. Book texts and lyrics belong to their respective rights holders, so supply your own data and follow the terms of any source you collect from.

## License

[MIT](LICENSE) © 2026 Vishesh Meena

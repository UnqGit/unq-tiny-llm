mod internal;
mod initial;

pub mod optimized;
pub mod naive;
pub use initial::initial_tokens;
pub use initial::build_initial_token_sequence;
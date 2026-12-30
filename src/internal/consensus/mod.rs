pub mod difficulty_adjustment; // for difficulty adjustment logic
pub mod pow; // for finding a nonce and hash that satisfy POW
pub mod error;
pub mod chain_manager; // for managing chain, not actual blocks

pub mod reorganization; // for fork reorganization
mod chain_work; // find work of the change

pub mod block_validator; // for validating the block

pub mod block_builder;// for creating block
use thiserror::Error;

#[derive(Error,Debug)]
pub enum ConsensusErr {
    //
    #[error("value of nonce has been exceed the limit")]
    NonceOverflowError,

    #[error("block size has crossed the max limit")]
    BlockSizeExceeded,

    #[error("No transaction available, block is empty")]
    NoTransactionFound,

    #[error("parent hash provided for the block does not exits")]
    ParentHashNotExits,

    #[error("merkle root in header does not match to all transaction")]
    MerkleRootNotMatched,

    #[error("block difficulty target not matched with current difficulty target" )]
    DifficultyTargetNotMatched,
    
    #[error("PoW not satisfied, block hash is greater than the target")]
    PowErr,

    #[error(" coinbase transaction has value that does not match reward + fees paid by transaction")]
    CoinBaseRewardNotValid
}
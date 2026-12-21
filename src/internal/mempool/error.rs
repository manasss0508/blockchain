use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, PartialEq,Error)]
pub enum MempoolError {
    #[error("transaction already exits in mempool")]
    AlreadyExists,
    #[error("transaction is invalid {0}")]
    InvalidTransaction(String),
    /// Couldn't calculate fee (inputs missing or outputs > inputs).
    #[error("invalid fees amount")]
    InvalidFee,
    #[error("fees is to low")]
    FeeTooLow { fee_rate: u64, min_fee_rate: u64 },
    /// It spends a coin another mempool tx already spends, and doesn't pay
    /// enough to replace it.
    #[error("")]
    ConflictNotReplaced(Uuid),
    #[error("mempool is full cannot hold more transaction")]
    MempoolFull,
}
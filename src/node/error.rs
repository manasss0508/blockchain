use thiserror::Error;
use crate::internal::consensus::error::ConsensusErr;
use crate::internal::mempool::error::MempoolError;
use crate::internal::transaction::error::ExeError;

// it wraps errors of every component that node uses
#[derive(Error, Debug)]
pub enum NodeError {
    #[error("transaction error: {0}")]
    Transaction(#[from] ExeError),

    #[error("mempool error: {0}")]
    Mempool(#[from] MempoolError),

    #[error("consensus error: {0}")]
    Consensus(#[from] ConsensusErr),
}

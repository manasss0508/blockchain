use thiserror::Error;

#[derive(Error,Debug)]
pub enum ConsensusErr {
    //
    #[error("value of nonce has been exceed the limit")]
    NonceOverflowError,
}
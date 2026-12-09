use thiserror::Error;
use uuid::Uuid;

#[derive(Error,Debug)]
pub enum ExeError {
    
    // validator related errors
    #[error("input coin does not exits in UTXO")]
    InputCoinDoesNotExits{
        tx_id : Uuid,
        index : u32
    },
    
    #[error("public hash provided for coin does not match")]
    PublicKeyHashNotMatch{
        tx_id : Uuid,
        index : u32
    },

    #[error("signature validation failed for the coin")]
    SignatureValidationFailed{
        tx_id : Uuid,
        index : u32
    }
}
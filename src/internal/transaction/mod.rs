pub mod utxo; // for utxo set
pub mod wallet_utxo; // for client utxo
pub mod coin; // for unspent coin
pub mod tx_executor; // it validates transaction and apply transaction to utxo
pub mod error;
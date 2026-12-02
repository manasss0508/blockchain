use serde::{Deserialize, Serialize};
use uuid::Uuid;
use postcard::heapless_v0_9::{self, heapless};
use crate::internal::crypto::hashing::{sha256, Hash, Binary};

// transaction that will be unsigned
#[derive(Serialize,Deserialize,Clone,Debug,PartialEq)]
pub struct Transaction{
    tx_id : Uuid, // id for this transaction 
    // version : u32, // to state the rule
    input : Vec<InputCoin>, // input unspent coins, that will be spent now
    output: Vec<OutputCoin>, // output coins, new UTXO
}


// coin that will be going to spend (input)
#[derive(Serialize,Deserialize,Clone,Debug,PartialEq)]
struct InputCoin {
    tx_id : Uuid, // transaction id of coin which we are going to spent
    index : u64, // index at which coin is available in transaction 
    script_sig : String, // coin unlocking script, at signing time it will scriptPubKey of output coin that will be spending
}

// new generated coin from the input (output)
#[derive(Serialize,Deserialize,Clone,Debug,PartialEq)]
struct OutputCoin{
    index: u64, // index at which coin will belong in transaction 
    value: f64, // value that will be in this coin
    script_pub_key: String, // locking script for this coin
}

impl Transaction {
    // creates new Transaction
    pub fn new(input : Vec<InputCoin>, output : Vec<OutputCoin>) -> Self {
        Self {
            tx_id: Uuid::new_v4(),
            input,
            output
        }
    }
    
    // 
    pub fn is_equal(&self, tx: &Transaction) -> bool {
        self.tx_id == tx.tx_id
    }

    // serialize the transaction  to binary
    fn serialize_to_bin(&self)-> Binary {
        let output:Binary = heapless_v0_9::to_vec(&self).unwrap();
        output
    }

    // it will first serialize transaction to binary and then hash it using sha256
    pub fn hash(&self) -> Hash {
        // serialize to binary
        let bin_tran = self.serialize_to_bin();

        // hash the binary
        let hash = sha256(bin_tran);

        hash
    }

    // signs the transaction with private key
    pub fn sign_trans() {
        todo!()
    }
    
}

impl InputCoin {
    // creates new inputcoin
     pub fn create(tx_id: Uuid, index: u64, script_sig : String,) -> Self {
        Self { tx_id, index, script_sig }
     }
}

impl OutputCoin {
    //creates new ouput coin
    pub fn create(index: u64, value:f64, script_pub_key: String) -> Self {
        Self { index, value, script_pub_key }
    }

}


/* testing transaction */

#[cfg(test)]
mod test {
    use crate::internal::primitives::transaction;

use super::*;

    #[test]
    fn test_(){
        let inputCoins = vec![
            InputCoin::create(Uuid::new_v4(),1,"transaction1".to_owned()),
            InputCoin::create(Uuid::new_v4(),2,"transaction1".to_owned()),
            InputCoin::create(Uuid::new_v4(),0,"transaction1".to_owned()),
        ];

        let outputCoins = vec![
            OutputCoin::create(1, 1.0,"unlocking script".to_owned()),
            OutputCoin::create(1, 0.5999999,"unlocking script".to_owned()),
        ];

        // creating transaction
        let transaction = Transaction::new(inputCoins, outputCoins);

        // test serialization
        println!(" bin : {:?}", transaction.clone().serialize_to_bin());

        // test hashing
        println!(" hash : {:?}",transaction.hash())

    }
    
}

pub fn create_transactions() -> Transaction {
    let inputCoins = vec![
        InputCoin::create(Uuid::new_v4(),1,"transaction1".to_owned()),
        InputCoin::create(Uuid::new_v4(),2,"transaction1".to_owned()),
        InputCoin::create(Uuid::new_v4(),0,"transaction1".to_owned()),
    ];

    let outputCoins = vec![
        OutputCoin::create(1, 1.0,"unlocking script".to_owned()),
        OutputCoin::create(1, 0.5999999,"unlocking script".to_owned()),
    ];

    // creating transaction
    let transaction = Transaction::new(inputCoins, outputCoins);

    transaction
}
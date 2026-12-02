use serde::{Deserialize, Serialize};
use uuid::Uuid;
use postcard::heapless_v0_9::{self, heapless};
use crate::internal::crypto::digital_signature::DigitalSignature;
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
    #[serde(skip_serializing_if = "Option::is_none")]
    script_sig_1 : Option<Vec<u8>>,//signature // coin unlocking script, at signing time it will scriptPubKey of output coin that will be spending
    #[serde(skip_serializing_if = "Option::is_none")]
    script_sig_2 : Option<Vec<u8>>,//public key hash
}

// new generated coin from the input (output)
#[derive(Serialize,Deserialize,Clone,Debug,PartialEq)]
struct OutputCoin{
    index: u64, // index at which coin will belong in transaction 
    value: f64, // value that will be in this coin
    script_pub_key_1: String,//script // locking script for this coin
    script_pub_key_2: Vec<u8>,//pub key hash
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

    // signs the transaction with private key, and key ScriptSig
    pub fn sign_tx(&mut self,signature:&DigitalSignature,owner_pub_key_hash:Hash) {
        // hash transaction
        let tx_hash = self.hash();

        // sign transaction
        let signed_hash = signature.sign(tx_hash);

        // add signature to ScriptSig
        let script_sig_1 = signed_hash.to_vec(); // signature
        let mut script_sig_2:Vec<u8> = Vec::new(); //public key
        script_sig_2.extend_from_slice(&owner_pub_key_hash);

        // add scriptSig to transaction's, all input coin
        (&mut self.input).iter_mut().for_each(|c| {
            c.script_sig_1 = Some(script_sig_1.clone());
            c.script_sig_2 = Some(script_sig_2.clone());
        });

    }
    
}

impl InputCoin {
    // creates new inputcoin
     pub fn create(tx_id: Uuid, index: u64) -> Self {
        Self { tx_id,
            index,
            script_sig_1 : None, // it none because before signing we dont have it,so while serialzing it will get ignore, after sign we will fill it
            script_sig_2 : None,
        }
     }
}

impl OutputCoin {
    //creates new ouput coin
    pub fn create(index: u64, value:f64, owner_pub_key_hash: Hash) -> Self {
        // script for verifying how can spend coin
        let script_pub_key_1 = "OP_DUP <pub_key_hash> OP_EQUALVERIFY OP_CHECKSIG".to_owned();
        // this hash can only spend this coin,
        let mut script_pub_key_2 = Vec::new();
        script_pub_key_2.extend_from_slice(&owner_pub_key_hash);
        Self { index, value, script_pub_key_1, script_pub_key_2}
    }

}


/* testing transaction */

#[cfg(test)]
mod test {
    use crate::internal::primitives::transaction;

use super::*;

    #[test]
    fn test_(){
        let receiver_public_key_hash = [5u8;32];
        let inputCoins = vec![
            InputCoin::create(Uuid::new_v4(),1,),
            InputCoin::create(Uuid::new_v4(),2,),
            InputCoin::create(Uuid::new_v4(),0,),
        ];

        let outputCoins = vec![
            OutputCoin::create(1, 1.0,receiver_public_key_hash),
            OutputCoin::create(1, 0.5999999,receiver_public_key_hash),
        ];

        // creating transaction
        let mut transaction = Transaction::new(inputCoins, outputCoins);

        // test serialization
        println!(" bin : {:?}", transaction.clone().serialize_to_bin());

        // test hashing
        println!(" hash : {:?}",transaction.hash());

        // signing transaction
        let signature = DigitalSignature::start();
        // pub key hash
        let pub_key_hash = signature.pub_key_hash();

        transaction.sign_tx(&signature, pub_key_hash);
        println!(" signed transaction : {:?}" ,transaction)

    }
    
}

pub fn create_transactions() -> Transaction {
    let inputCoins = vec![
        InputCoin::create(Uuid::new_v4(),1,),
        InputCoin::create(Uuid::new_v4(),2,),
        InputCoin::create(Uuid::new_v4(),0)
    ];

    let outputCoins = vec![
        OutputCoin::create(1, 1.0,[0u8;32]),
        OutputCoin::create(0, 0.5999999,[0u8;32]),
    ];

    // creating transaction
    let transaction = Transaction::new(inputCoins, outputCoins);

    transaction
}
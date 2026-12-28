use serde::{Deserialize, Serialize};
use uuid::Uuid;
use postcard::heapless_v0_9::{self, heapless};
use crate::internal::crypto::digital_signature::DigitalSignature;
use crate::internal::crypto::hashing::{sha256, Hash, Binary};
use crate::internal::transaction::coin::OutputPoint;

pub const COINBASE_TX_REWARD:f64 = 50.0;

// coin that will be going to spend (input)
#[derive(Serialize,Deserialize,Clone,Debug,PartialEq)]
pub struct InputCoin {
    pub out_point : OutputPoint,
    pub value: f64, // value that will be in this coin
    #[serde(skip_serializing_if = "Option::is_none")]
    pub script_sig_1 : Option<Vec<u8>>,//signature // coin unlocking script, at signing time it will scriptPubKey of output coin that will be spending
    #[serde(skip_serializing_if = "Option::is_none")]
    pub script_sig_2 : Option<Vec<u8>>,//public key bytes
}

impl InputCoin {
    // creates new inputcoin
     pub fn create(tx_id: Uuid, index: u32, value: f64) -> Self {
        let out_point = OutputPoint {
                tx_id,
                index
            };

        Self { 
            out_point, 
            value,
            script_sig_1 : None, // it none because before signing we dont have it,so while serialzing it will get ignore, after sign we will fill it
            script_sig_2 : None,
        }
     }
}

// new generated coin from the input (output)
#[derive(Serialize,Deserialize,Clone,Debug,PartialEq)]
pub struct OutputCoin{
    pub index: u64, // index at which coin will belong in transaction
    pub value: f64, // value that will be in this coin
    pub script_pub_key_1: String,//script // locking script for this coin
    pub script_pub_key_2: Vec<u8>,//pub key hash
}


impl OutputCoin {
    //creates new ouput coin
    pub fn create(index: u64, value:f64, owner_pub_key_hash: Hash) -> Self {
        // script for verifying how can spend coin
        let script_pub_key_1 = "OP_DUP <pub_key_hash> OP_HASH_EQUALVERIFY OP_CHECKSIG".to_owned();
        // this hash can only spend this coin,
        let mut script_pub_key_2 = Vec::new();
        script_pub_key_2.extend_from_slice(&owner_pub_key_hash);
        Self { index, value, script_pub_key_1, script_pub_key_2}
    }

}

// transaction that will be unsigned
#[derive(Serialize,Deserialize,Clone,Debug,PartialEq)]
pub struct Transaction{
    pub tx_id : Uuid, // id for this transaction
    // version : u32, // to state the rule
    pub input : Vec<InputCoin>, // input unspent coins, that will be spent now
    pub output: Vec<OutputCoin>, // output coins, new UTXO
    pub is_coinbase: bool,
}


impl Transaction {
    // creates new Transaction
    pub fn new(input : Vec<InputCoin>, output : Vec<OutputCoin>) -> Self {
        Self {
            tx_id: Uuid::new_v4(),
            input,
            output,
            is_coinbase: false,
        }
    }

    // it creates a coinbase transaction for minner
    pub fn create_coinbase_transaction(reward: f64,minner_pub_key_hash: Hash) -> Self {
        // creating a output coin
        let output_coins = vec![OutputCoin::create(0,reward,minner_pub_key_hash)];

        // creating a input coin
        let input_coins: Vec<InputCoin> = Vec::new();

        Self{
            tx_id: Uuid::new_v4(),
            input: input_coins,
            output: output_coins,
            is_coinbase: true,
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

    // size of transaction
    pub fn size(&self) -> usize {
        // serialize to binary
        let bin = self.serialize_to_bin();
        let size = bin.len(); // size to tx
        size
    }

    
    // calculates fees paid to minner through this transaction
    // logic : input - output = fees, that leftover is fees of minner
    pub fn calculate_fees(&self) -> f64 {
        // total input values
        let total_input_values =  self.input.iter()
        .map(|ic| ic.value)
        .sum::<f64>();

        // total output values
        let total_output_values = self.output.iter()
        .map(|oc| oc.value)
        .sum::<f64>();
        
        total_input_values - total_output_values
    }

    // signs the transaction with private key, and key ScriptSig
    pub fn sign_tx(&mut self,signature:&DigitalSignature,owner_pub_key_bytes:Vec<u8>) {
        // hash transaction
        let tx_hash = self.hash();

        // sign transaction
        let signed_hash = signature.sign(tx_hash);

        // add signature to ScriptSig
        let script_sig_1 = signed_hash.to_vec(); // signature
        let mut script_sig_2:Vec<u8> = owner_pub_key_bytes; //public key

        // add scriptSig to transaction's, all input coin
        (&mut self.input).iter_mut().for_each(|c| {
            c.script_sig_1 = Some(script_sig_1.clone());
            c.script_sig_2 = Some(script_sig_2.clone());
        });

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
            InputCoin::create(Uuid::new_v4(),1,0.5),
            InputCoin::create(Uuid::new_v4(),2,0.3),
            InputCoin::create(Uuid::new_v4(),0,0.7),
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
        let pub_key_hash = signature.pub_key_bytes();

        transaction.sign_tx(&signature, pub_key_hash);
        println!(" signed transaction : {:?}" ,transaction)

    }
    
}

pub fn create_transactions() -> Transaction {
    let input_coins = vec![
        InputCoin::create(Uuid::new_v4(),1,0.5),
        InputCoin::create(Uuid::new_v4(),2,0.3),
        InputCoin::create(Uuid::new_v4(),0,0.7)
    ];

    let output_coins = vec![
        OutputCoin::create(1, 1.0,[0u8;32]),
        OutputCoin::create(0, 0.5999999,[0u8;32]),
    ];

    // creating transaction
    let transaction = Transaction::new(input_coins, output_coins);

    transaction
}
use crate::internal::transaction::coin::UnspentCoin;
use crate::internal::transaction::error::ExeError;
use crate::internal::transaction::utxo::GlobalUtxoSet;
use crate::internal::primitives::transaction::{InputCoin, Transaction};
use crate::internal::transaction::coin::OutputPoint;
use sha2::{Sha256};
use sha2::Digest;
use k256::ecdsa::{signature::hazmat::{PrehashVerifier}, Signature, VerifyingKey};

// it is validator for transaction, it will take the transaction and check input coin if they exits.
// it will use input coin ScriptSig(unlocking) script to verify it against old ouput and return true if everything went well
pub struct TransactionValidator {
    utxo : GlobalUtxoSet,
}

impl TransactionValidator {

    // start the validator
    pub fn init(utxo: GlobalUtxoSet) -> Self {
        Self{
            utxo
        }
    }

    // it perform verification using script
    fn script_interpreter(utxo:&UnspentCoin, input_coin: &InputCoin, tx :&Transaction) -> Result<(),ExeError>{
        println!("======================== Executing scripts ============================");
        // locking script transaction option
        let mut opcodes:Vec<&str> = utxo.script_pub_key_1.split(" ").collect();
        //opcodes.reverse();
        println!(" script : {:?}",&opcodes);

        // locking script pub hash
        let pub_key_hash_locking = &utxo.script_pub_key_2; // public key in locking script

        // unlocking script signature
        let signature = input_coin.script_sig_1.as_ref().unwrap().clone();

        // unlocking script pub key
        let pub_key_bytes = input_coin.script_sig_2.as_ref().unwrap().clone(); // public key unlocking script

        let mut stack = vec![signature,pub_key_bytes];

        // executing opcodes
        for op in opcodes.iter() {
            println!("current opcode : {}",op);
            let res = match op {
                // duplicate public hash in stack
                &"OP_DUP" => {
                    println!("running opcode OP_DUP");

                    let hash = stack.pop().unwrap();
                    let hash2 = hash.clone();
                    stack.push(hash);
                    stack.push(hash2);

                },


                // ignore
                &"<pub_key_hash>" => {},

                // verify pub hash of locking script and pub hash of unlocking script if they are equal
                &"OP_HASH_EQUALVERIFY" => {
                    println!("running opcode OP_EQUALVERIFY");

                    let public_key_bytes = stack.pop().unwrap(); // public key bytes in unlocking script
                    let public_key_hash_unlocking = Sha256::digest(&public_key_bytes).0; // hashing
                    let mut public_key_hash_unlocking_vec = Vec::new();
                    public_key_hash_unlocking_vec.extend_from_slice(&public_key_hash_unlocking);

                    // match pub key hasheh of locking and unlocking script
                    if &public_key_hash_unlocking_vec != pub_key_hash_locking {
                        return Err(ExeError::InputCoinDoesNotExits{
                            tx_id:input_coin.out_point.tx_id,
                            index:input_coin.out_point.index,
                        });
                    }
                },

                // verify the signature
                &"OP_CHECKSIG" => {;
                    println!("running opcode OP_CHECKSIG");

                    // clone the tx
                    let mut tx1 = tx.clone();
                    tx1.input.iter_mut().for_each(|i|{
                        i.script_sig_1 = None;
                        i.script_sig_2 = None;
                    });

                    println!("{:?}",tx1);

                    // hash the transaction
                    let tx_hash = tx1.hash();




                    // verify the signature with public key , again tx hash
                    let public_key_bytes = stack.pop().unwrap(); // public key bytes in unlocking script

                    // creating signing key from bytes
                    let verifying_key = VerifyingKey::from_sec1_bytes(&public_key_bytes).unwrap();

                    // signature
                    let signature_bytes = stack.pop().unwrap();
                    let signature = Signature::from_slice(&signature_bytes).unwrap();

                    if let Err(_) = verifying_key.verify_prehash(&tx_hash, &signature) {
                        return Err(ExeError::SignatureValidationFailed {
                            tx_id:input_coin.out_point.tx_id,
                            index:input_coin.out_point.index,
                        });
                    }

                },
                
                _ =>{}
            };
        };

        Ok(())
    }

    //
    pub fn validate(&self, tx: &Transaction) -> Result<Vec<UnspentCoin>,ExeError>{
        println!("======================== validating transaction ============================");

        // check if every input coin exits utxo
        for ic in tx.input.iter() {
            // if coin does not exist return error
            if !(self.utxo.is_coin_included(&ic.out_point))  {
                return Err(ExeError::InputCoinDoesNotExits{
                    tx_id:ic.out_point.tx_id,
                    index:ic.out_point.index,
                });
            }
        }

        // if every coin exits in utxo then start verifying scripts
        // verifying coin using script
        println!("======================== checking every coin scripts ============================");
        for ic in tx.input.iter() {
            // getting unspent coin
            let utxo = self.utxo.get(&ic.out_point).unwrap();

            // verifying coin using scripts
            TransactionValidator::script_interpreter(utxo,ic,tx)?;

        };

        // at this point all input coin are verified and spendable
        // so we can create UTXO
        let mut utxos:Vec<UnspentCoin> = Vec::new();
        tx.output.iter().for_each(|out|{
            let utxo = UnspentCoin {
                out_point : OutputPoint {
                    tx_id: tx.tx_id,
                    index: out.index as u32,
                },
                value: out.value,
                script_pub_key_1: out.script_pub_key_1.clone(),
                script_pub_key_2: out.script_pub_key_2.clone(),
            };
            utxos.push(utxo);
        });

        // returning new unspent coins
        Ok(utxos)

    }

    //
    pub fn apply_transaction(&mut self, tx: &Transaction) -> Result<(),ExeError>  {
        println!("======================== inside applying transaction ============================");
        // validating transaction and getting new utxo
        let utxos = self.validate(tx)?;
        println!("======================== done validating transaction ============================");
        println!("======================== new UTXOs  ============================");
        println!("{:?}",utxos);

        // removing older utxo, which are input coins in current transactions
        tx.input.iter().for_each(|input_coin|{
            self.utxo.remove(&input_coin.out_point);
        });

        // inserting new utxo into set
        for utxo in utxos {
            self.utxo.add(utxo);
        }

        Ok(())
    }
}


mod test {
    use sha2::{Sha256,Digest};
    use uuid::Uuid;
    use crate::internal::crypto::digital_signature::DigitalSignature;
    use crate::internal::transaction::coin::{OutputPoint, UnspentCoin};
    use crate::internal::transaction::tx_validator::TransactionValidator;
    use crate::internal::transaction::utxo::GlobalUtxoSet;
    use crate::internal::primitives::transaction::{InputCoin, OutputCoin, Transaction};

    #[test]
    fn test() {
        // creating digital signature ==============================================================
        let signature = DigitalSignature::start();

        // creating utxo set =======================================================================
        let mut utxo_set = GlobalUtxoSet::init();
        let s = Sha256::digest(&signature.pub_key_bytes()).0;
        let mut s2 = Vec::new();
        s2.extend_from_slice(&s);

        let _ = utxo_set.add(UnspentCoin{
            out_point : OutputPoint {
                tx_id : Uuid::parse_str("0c7c5b00-9666-430a-96b4-31cf9d45c96f").unwrap(),
                index: 0,
            },
            value: 1.11,
            script_pub_key_1 : "OP_DUP <pub_key_hash> OP_HASH_EQUALVERIFY OP_CHECKSIG".to_owned(), // script
            script_pub_key_2 : s2.clone(), // pub key hash
        });

        let _ = utxo_set.add(UnspentCoin{
            out_point : OutputPoint{
                tx_id : Uuid::parse_str("07e2d78d-3f0e-433e-a12c-dfe130d5fed9").unwrap(),
                index: 2,
            },
            value: 1.11,
            script_pub_key_1 : "OP_DUP <pub_key_hash> OP_HASH_EQUALVERIFY OP_CHECKSIG".to_owned(), // script
            script_pub_key_2 : s2.clone(), // pub key hash
        });
        println!("======================== utxo set ============================");
        println!("{:?}",utxo_set);

        // creating transaction validator ==========================================================
        let mut validator = TransactionValidator::init(utxo_set);

        // creating transaction ====================================================================
        let input_coins = vec![
            InputCoin::create(Uuid::parse_str("0c7c5b00-9666-430a-96b4-31cf9d45c96f").unwrap(),0,0.9),
            InputCoin::create(Uuid::parse_str("07e2d78d-3f0e-433e-a12c-dfe130d5fed9").unwrap(),2,0.8)
        ];

        let output_coins = vec![
            OutputCoin::create(1, 1.0,[0u8;32]),
            OutputCoin::create(0, 0.5999999,[0u8;32]),
        ];

        let mut transaction = Transaction::new(input_coins, output_coins);

        // singing the transaction
        transaction.sign_tx(&signature,signature.pub_key_bytes());

        // simulating transaction received at node side =============================================
        let mut tx_received = transaction;

        // validating transaction and applying transaction using validator
        println!("======================== applying transaction ============================");
        println!("{:?}",tx_received);
        match validator.apply_transaction(&tx_received) {
            Ok(()) => {
                println!("======================== transaction sucessfull ============================");
                println!("======================== Current utxo after transaction ============================");
                println!("{:?}",validator.utxo);
            }
            Err(e) => {
                println!("{}",e);
            }
        }

    }
}




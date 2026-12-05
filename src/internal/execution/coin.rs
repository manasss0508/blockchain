use uuid::Uuid;
use crate::internal::crypto::hashing::Hash;

#[derive(Debug)]
pub struct UnspentCoin{
    pub  tx_id : Uuid, // tx id that this coin belongs to 
    pub  index: u32, // at what id this coin is in tx 
    pub value: f64, // amount this coin contains
    pub script_pub_key_1 : String, // script
    pub script_pub_key_2 : Vec<u8>, // pub key hash
}

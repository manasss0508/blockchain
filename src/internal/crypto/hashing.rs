use sha2::{Sha256, Digest};
use postcard::{
    heapless_v0_9::{heapless}
};

pub type Hash = [u8; 32];
pub type Binary = heapless::Vec<u8,512>;


pub fn sha256(bin_data: heapless::Vec<u8,512>) -> Hash{
    let hash = Sha256::digest(bin_data).0;
    hash
}


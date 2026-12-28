
use crate::internal::crypto::hashing::{Hash,Binary};
use crate::internal::primitives::transaction::{Transaction,create_transactions};
use crate::internal::crypto::merkle_tree::{construct_merkle_tree, generate_merkle_proof};
use serde::{Serialize,Deserialize};
use postcard::heapless_v0_9::{heapless, to_vec};
use rs_merkle::{MerkleProof, algorithms};
use sha2::{Sha256, Digest};
use uuid::Uuid;
use std::time::{SystemTime,UNIX_EPOCH};
use crate::internal::consensus::difficulty_adjustment::INITIAL_DIFFICULTY_BITS;

const GENESIS_BLOCK_ID:&str = "50833915-025c-4079-aeff-ea8b2a509577";
pub const GENESIS_BLOCK_PREV_HASH:Hash = [0u8;32];


pub const GENESIS_BLOCK_HASH:Hash = [167, 97, 65, 43, 126, 235, 57, 39, 133, 200, 90, 220, 53, 14, 190, 229, 220, 149, 56, 71, 152, 52, 127, 252, 189, 208, 23, 151, 71, 241, 7, 200];

const GENESIS_BLOCK_CREATION_TIME_IN_SECS:u32 = 1796724721;

// it represent block, in blockchain
#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct Block{
    pub header : BlockHeader,
    pub body : BlockBody, // body of te block
}
impl Block {
    // it will create coinbase transaction, then blockbody, block header, and at end then it will create block
    // cb_reward = coinbase reward = reward(50.0) + total fees
    pub fn new(mut tx: Vec<Transaction>, version: u32, prev_hash: Hash,minner_pub_key_hash: Hash,n_bit: u32) -> Self {
        // calculating total fees
        let total_fees = tx.iter().map(|t|t.calculate_fees()).sum::<f64>();

        //creating coin base transaction , reward "50.0" btc
        let cb_tx = Transaction::create_coinbase_transaction(50.0 + total_fees,minner_pub_key_hash);

        // adding coinbase transaction at first place
        tx.insert(0,cb_tx);

        // creating body
        let body = BlockBody::new(tx);


        // creating header
        let header = BlockHeader::new(version,prev_hash, &body,n_bit);

        Self {
            header,
            body
        }
    }

    // it will create genesis block
    // timestamp was the issue so hash was changing, so created constant timestamp
    pub fn create_genesis_block() -> Self {
        //creating coin base transaction , reward "50.0" btc
        let mut cb_tx = Transaction::create_coinbase_transaction(50.0,[0u8;32]);
        cb_tx.tx_id = Uuid::parse_str(GENESIS_BLOCK_ID).unwrap();
        // minner_pub_key_hash is [0u8;32] because this transaction cannot be consumed by anyone

        // creating transactions
        let tx = vec![cb_tx];

        // creating body
        let body = BlockBody::new(tx);


        // creating header
        let mut header = BlockHeader::new(1,GENESIS_BLOCK_PREV_HASH, &body,INITIAL_DIFFICULTY_BITS);
        header.timestamp = 1796724721;

         let gb = Self {
            header,
            body
        };

        let hash = gb.header.hash();

        println!("{:?}",hash);

        assert_eq!(hash,GENESIS_BLOCK_HASH);

        gb


    }

    // it will check if transaction is their in the block, if it exits then it will return its index,
    // merkle proof, merkle root
    pub fn is_transaction_included(&self , tx:Transaction)
        -> Option<(usize /*transaction index*/,usize /*total tx*/,MerkleProof<algorithms::Sha256>,Hash /*merkle root*/)> {
        
        // finding index of transaction
        let index_of_tx = (&self.body.0).iter()
            .position(|tx1| tx1.is_equal(&tx) );
        
        // transaction exits
        if let Some(tx_index) = index_of_tx {
            // generating merkle proof
            let proof = generate_merkle_proof(self.body.0.clone(),tx_index);
            return Some((tx_index,self.body.0.len(),proof,self.header.merkle_root))
            
        } else { // transaction not exits
            None
        }
    }

    pub fn serialize_to_bin(&self) -> Binary {
        let data: heapless::Vec<u8,512> = to_vec(&self).unwrap();
        data
    }
}


// represent header of the block
#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct BlockHeader {
    pub version: u32, // used to determine which rule will block follow
    pub prev_hash: Hash, // hash of the previous block
    pub merkle_root: Hash, // merkle root, that represent each transaction in block body
    pub timestamp: u32, // unix timestamp in utc which will be in integer
    pub n_bit: u32, // target in compact format,
    pub nonce: u32, //
}


impl BlockHeader {
    // creates new block header
    pub fn new(version: u32, prev_hash:Hash, body: &BlockBody,n_bit:u32) -> Self {
        BlockHeader {
            version,
            prev_hash,
            merkle_root : body.calculate_merkle_root(),
            timestamp : current_timestamp(),
            n_bit: n_bit,
            nonce:0,
        }
    }

    // serialize block header to binary
    fn serialize_to_bin(&self) -> Binary {
        let data: heapless::Vec<u8,512> = to_vec(&self).unwrap();
        data
    }

    // generates block header hash
    pub fn hash(&self) -> Hash {
        // converting block header to binary
        let bin_data = self.serialize_to_bin();

        // hashing the block header
        let hash = Sha256::digest(&bin_data).0;

        hash

    }
}

// represent body of the block
#[derive(Serialize,Deserialize,Clone,Debug)]

pub struct BlockBody(pub Vec<Transaction>);

impl BlockBody {
    // creates new block body
    pub fn new(tx : Vec<Transaction>) -> Self {
        BlockBody(tx)
    }

    // creates merkle tree and returns merkle root
    pub fn calculate_merkle_root(&self) -> Hash {
        // construct merkle tree
        let merkle_tree = construct_merkle_tree(self.0.clone());

        // getting merkle root
        let merkle_root = merkle_tree.root().unwrap();

        merkle_root
    }
}

// to get current timestamp
fn current_timestamp() -> u32 {
    //
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as u32
}

#[cfg(test)]
mod test {
    use crate::internal::consensus::difficulty_adjustment::DifficultyParams;
    use crate::internal::primitives::block::{Block, BlockBody, BlockHeader};
    use crate::internal::primitives::transaction::create_transactions;

    #[test]
    fn test_block_body() {
        // transactions
        let transactions = vec![
            create_transactions(),
            create_transactions(),
            create_transactions(),
            create_transactions(),
            create_transactions(),
        ];

        // creating block body
        let body = BlockBody::new(transactions);
        println!(" body  : {:?}", body);

        // merkle root calculation
        let merkle_root = body.calculate_merkle_root();
        println!(" body merkle root : {:?}",merkle_root);
    }

    #[test]
    fn test_block_header() {
        // transactions
        let transactions = vec![
            create_transactions(),
            create_transactions(),
            create_transactions(),
            create_transactions(),
            create_transactions(),
        ];

        // creating block body
        let body = BlockBody::new(transactions);

        // ========================= test block header
        let prev_hash:[u8;32] = [
            0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08,
            0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F, 0x10,
            0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18,
            0x19, 0x1A, 0x1B, 0x1C, 0x1D, 0x1E, 0x1F, 0x20,
        ];

        // creating initiating difficulty adjuster
        let difficulty_adjuster = DifficultyParams::start();
        let target = difficulty_adjuster.current_difficulty_bit;

        //create block header
        let block_header = BlockHeader::new(1,prev_hash,&body,target);
        println!(" block-header : {:?}", block_header);

        // hashing block header
        let hash = block_header.hash();
        println!(" block-header hash : {:?}",hash)
    }

    #[test]
    fn test_create_block() {
        // transactions
        let transactions = vec![
            create_transactions(),
            create_transactions(),
            create_transactions(),
            create_transactions(),
            create_transactions(),
        ];

        let prev_hash:[u8;32] = [
            0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08,
            0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F, 0x10,
            0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18,
            0x19, 0x1A, 0x1B, 0x1C, 0x1D, 0x1E, 0x1F, 0x20,
        ];

        let version:u32 = 1;

        // creating initiating difficulty adjuster
        let difficulty_adjuster = DifficultyParams::start();
        let target = difficulty_adjuster.current_difficulty_bit;

        // creating block
        let block  = Block::new(transactions,version,prev_hash,[5u8;32],target);
        println!(" block : {:?}",block);
    }

    #[test]
    fn test_create_genesis_create_block() {
        let block = Block::create_genesis_block();
        println!("{:?}",block)
    }
}
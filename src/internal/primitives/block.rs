
use crate::internal::crypto::hashing::{Hash,Binary};
use crate::internal::primitives::transaction::{Transaction,create_transactions};
use crate::internal::crypto::merkle_tree::{construct_merkle_tree, generate_merkle_proof};
use serde::{Serialize,Deserialize};
use postcard::heapless_v0_9::{heapless, to_vec};
use rs_merkle::{MerkleProof, algorithms};
use sha2::{Sha256, Digest};

// it represent block, in blockchain
#[derive(Serialize,Deserialize,Clone,Debug)]
pub struct Block{
    header : BlockHeader,
    body : BlockBody, // body of te block
}
impl Block {
    // it will create coinbase transaction, then blockbody, block header, and at end then it will create block
    pub fn new(tx: Vec<Transaction>, version: u32, prev_hash: Hash,minner_pub_key_hash: Hash) -> Self {
        //creating coin base transaction , reward "50.0" btc
        let cb_tx = Transaction::create_coinbase_transaction(50.0,minner_pub_key_hash);

        // creating body
        let mut body = BlockBody::new(tx);

        // adding coin base transaction at front in block body
        (&mut body.0).insert(0,cb_tx);

        // creating header
        let header = BlockHeader::new(version,prev_hash, &body);

        Self {
            header,
            body
        }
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
}


// represent header of the block
#[derive(Serialize,Deserialize,Clone,Debug)]
struct BlockHeader {
    version: u32, // used to determine which rule will block follow
    prev_hash: Hash, // hash of the previous block
    merkle_root: Hash, // merkle root, that represent each transaction in block body
}


impl BlockHeader {
    // creates new block header
    pub fn new(version: u32, prev_hash:Hash, body: &BlockBody) -> Self {
        BlockHeader {
            version,
            prev_hash,
            merkle_root : body.calculate_merkle_root(),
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

struct BlockBody(Vec<Transaction>);

impl BlockBody {
    // creates new block body
    pub fn new(tx : Vec<Transaction>) -> Self {
        BlockBody(tx)
    }

    // creates merkle tree and returns merkle root
    fn calculate_merkle_root(&self) -> Hash {
        // construct merkle tree
        let merkle_tree = construct_merkle_tree(self.0.clone());

        // getting merkle root
        let merkle_root = merkle_tree.root().unwrap();

        merkle_root
    }
}

#[cfg(test)]
mod test {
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

        //create block header
        let block_header = BlockHeader::new(1,prev_hash,&body);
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

        // creating block
        let block  = Block::new(transactions,version,prev_hash,[5u8;32]);
        println!(" block : {:?}",block);
    }
}
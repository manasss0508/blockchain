use std::collections::HashMap;
use std::io::Chain;
use crate::internal::crypto::hashing::Hash;
use crate::internal::primitives::block::{Block, GENESIS_BLOCK_HASH, GENESIS_BLOCK_PREV_HASH};

pub struct BlockIndex{
    pub hash: Hash,
    pub prev_hash: Hash,
    pub block_height: u64,
    // most accumulate work this block = work until prev block + work of this block
    pub work:u64
}

pub struct ChainManager{
    // all known blocks mapped with their index
    blocks : HashMap<Hash,BlockIndex>,

    // current active chain tip
    current_tip : Hash,

    // current active chain height
    height : u64,
}

impl ChainManager {
    // it will create new ChainManager,also chain manager will have the genesis block in it
    fn new(genesis_block: &Block) -> Self {
        // for genesis block
        let genesis_block_hash = genesis_block.header.hash();
        let block_index_genesis = BlockIndex {
            hash : genesis_block_hash,
            prev_hash : genesis_block.header.prev_hash,
            block_height : 0, // at genesis block height will be 0
            work : 0, // also work will be 0
        };

        let mut map = HashMap::new();
        map.insert(genesis_block_hash,block_index_genesis);

        ChainManager {
            blocks : map,
            current_tip: genesis_block_hash,
            height: 0
        }
    }

    // add new block to chain
    fn add(&mut self, block : &Block) {
        // do the validation of block ============ we will do this part later

        // add it to chain ================
        let curr_block_hash = block.header.hash();

        // creating block index
        let block_index = BlockIndex {
            hash: curr_block_hash,
            prev_hash : block.header.prev_hash,
            block_height: self.height + 1,
            work : 0, // we will now declare it has zero ,after implementing most accumulate work the update it
        };

        // adding block index to maps
        self.blocks.insert(curr_block_hash,block_index);

        // updating tip
        self.current_tip = curr_block_hash;

        // updating height
        self.height = self.height + 1;

    }

    fn get_active_tip(&self) -> Hash {
        self.current_tip
    }
    
    fn get_active_height(&self) -> u64 {
        self.height
    }

}
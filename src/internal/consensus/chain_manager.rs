use std::collections::{HashMap, HashSet};
use std::io::Chain;
use std::ptr::hash;
use primitive_types::U256;
use crate::internal::consensus::chain_work::{calculate_accumulate_work, calculate_block_work};
use crate::internal::consensus::difficulty_adjustment::decode_compact;
use crate::internal::crypto::hashing::Hash;
use crate::internal::primitives::block::{Block, GENESIS_BLOCK_HASH, GENESIS_BLOCK_PREV_HASH};

#[derive(Clone)]
pub struct BlockIndex{
    pub hash: Hash,
    pub prev_hash: Hash,
    pub block_height: u64,
    // most accumulate work this block = work until prev block + work of this block
    pub work:U256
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
    pub fn new(genesis_block: &Block) -> Self {
        // for genesis block
        let genesis_block_hash = genesis_block.header.hash();
        let block_index_genesis = BlockIndex {
            hash : genesis_block_hash,
            prev_hash : genesis_block.header.prev_hash,
            block_height : 0, // at genesis block height will be 0
            work : U256::zero(), // also work will be 0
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
    pub fn add(&mut self, block : &Block) {
        // ===================== adding block to chain 

        // 1. find parent of the block - for now we will assume that parent is their in chain
        let parent = self.blocks.get(&block.header.prev_hash).unwrap();
        let parent_work = parent.work;

        // 2. calculating blocks work
        let block_target = block.header.n_bit;
        let (block_target_decode_256,_,_) = decode_compact(block_target);
        let block_work = calculate_block_work(block_target_decode_256);

        // 3. add it to chain ================
        let curr_block_hash = block.header.hash();

        // creating block index
        let block_index = BlockIndex {
            hash: curr_block_hash,
            prev_hash : block.header.prev_hash,
            block_height: parent.block_height + 1,
            work : calculate_accumulate_work(parent_work,block_work), // most accumulate work till this block
        };

        // adding block index to maps
        self.blocks.insert(curr_block_hash,block_index);

        // =============================== resolving all forks

        // 4. get all tips
        let tips = self.get_all_chain_tip();

        // that means chain currently has only one tip, so that will be the only best tip
        if tips.len() == 1 {
            // updating tip
            self.current_tip = curr_block_hash;

            // updating height
            self.height = self.height + 1;
        }

        // 5. getting best valid chain, and chain which are not best
        let (best_tip,tips_reorg) = self.get_best_valid_chain(tips);

        if best_tip.len() == 1 {
            self.height = self.blocks.get(&best_tip[0]).unwrap().block_height; // because if tip get update, height in chain manager should match that tip
            self.current_tip = best_tip[0]; // updating tip
        }else{
            // check if any of tip is active tip
            let mut any_tip_as_active :bool = false;
            for tip in best_tip.iter() {
                if tip == &self.current_tip {
                    any_tip_as_active = true;
                }
            }

            if !any_tip_as_active {
                self.height = self.blocks.get(&best_tip[0]).unwrap().block_height; // because if tip get update, height in chain manager should match that tip
                self.current_tip = best_tip[0]
            }
        }


        // 6. reorganize the tips that are not  best
        self.reorganize(tips_reorg);
    }

    pub fn get_active_tip(&self) -> Hash {
        self.current_tip
    }
    
    pub fn get_active_height(&self) -> u64 {
        self.height
    }

    // it get tips of branches of the chain(occurs due to fork)
    /*
    algorithm :
          1. Iterate over all blocks.
          2. Collect every block's previous_hash.
          3. These hashes represent blocks that have at least one child.
          4. Iterate over all blocks again.
          5. Any block whose hash is not in that collection is a tip
    */
    fn get_all_chain_tip(&self) -> Vec<(Hash,BlockIndex)> {
        //hashset to store all prev_hash with no duplicate, because fork point will have multiple childs
        let mut set:HashSet<&Hash> = HashSet::new();

        // collection hash which represent block which atleast has one child
        for (key,value) in self.blocks.iter() {
            //if block is starting , meaning genesis block we dont to take its prev_hash
            if key == &GENESIS_BLOCK_HASH {
                continue;
            }
            // adding all prev hash to
            set.insert(&value.prev_hash);
        }
        //after this set will have hash which represent block which atleast has one child
        // hash that is not present in this set will be the tip

        // finding tip
        let tips = self.blocks.iter()
            .filter(|(hash,_)|{
                !set.contains(hash)
            })
            .map(|(hash,block_index)|{
                ((*hash),block_index.clone())
            })
            .collect();

        tips
    }

    fn get_best_valid_chain(&self,mut tips : Vec<(Hash,BlockIndex)>) -> (Vec<(Hash)>, Vec<(Hash,BlockIndex)>) {
        let mut max_work =U256::zero();
        let mut best_tip:Vec<Hash> = Vec::new();

        // finding all best tips -
        for (hash,block) in tips.iter() {
            if max_work < block.work {
                max_work = block.work; // updating max work
                best_tip.clear(); // removing all elements from the vec
                best_tip.push(hash.clone())
            }else if max_work == block.work {
                //max_work remain same
                // one more tip will be added to best_tip
                best_tip.push(hash.clone())
            }
        } // here we will vec with best tips

        // filtering out best_tip from tip
        for value in best_tip.iter() {
            let pos = tips.iter().position(|x|{
                &x.0 == value
            }).unwrap();

            // remove this from the tips
            tips.remove(pos);
        }

        (best_tip,tips)
    }
    
    pub fn is_hash_exist(&self, h: &Hash) -> Option<&BlockIndex> {
        self.blocks.get(h)
    }
    
    

    fn reorganize(&mut self, tips:  Vec<(Hash,BlockIndex)>)  {
        todo!()
    }
}       
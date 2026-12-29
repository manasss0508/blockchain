use rand_core::block;

use crate::internal::consensus::block_builder::{self, BlockBuilder};
use crate::internal::consensus::chain_manager::{self, ChainManager};
use crate::internal::consensus::difficulty_adjustment::DifficultyParams;
use crate::internal::consensus::pow::proof_of_work;
use crate::internal::crypto::hashing::Hash;
use crate::internal::mempool;
use crate::internal::mempool::mempool::{DEFAULT_MAX_SIZE_BYTES, DEFAULT_MIN_FEE_RATE, Mempool};
use crate::internal::primitives::block::Block;
use crate::internal::primitives::transaction::Transaction;
use crate::internal::storage::Storage;
use crate::internal::transaction::tx_validator::{self, TransactionValidator};
use crate::internal::transaction::utxo::GlobalUtxoSet;
use crate::node::error::NodeError;
use std::result;
use std::sync::mpsc::channel;

enum MinnerResult {
    Success(Block),
    Failed(Block)
}

// it owns every component and decides order in which they are called,
// it does not contain any validation or consensus rules itself
pub struct Node {
    // block metadata, active tip and height
    chain: ChainManager,

    // validates transactions, it also owns the GlobalUtxoSet
    tx_validator: TransactionValidator,

    // valid but unconfirmed transactions
    mempool: Mempool,

    // gives n_bit expected for the next block
    difficulty: DifficultyParams,

    // full blocks and undo data
    // storage: Storage,

    // receives the coinbase reward
    miner_pub_key_hash: Hash,

    //
    block_builder : BlockBuilder,

    // minner will be another thread
    minner_block_sender : std::sync::mpsc::Sender<Block>,
    //minner_result_reciver: std::sync::mpsc::Receiver<MinnerResult>
}

// public operations
impl Node {
    // load state from storage, or create genesis block on first run
    pub fn new(miner_pub_key_hash: Hash) -> Result<Self, NodeError> {
        // lets assume node is starting ffor first time now
        // create utxo set and transaction validator
        let tx_validator = TransactionValidator::init(GlobalUtxoSet::init());

        // creating mempool
        let mempool = Mempool::new(DEFAULT_MAX_SIZE_BYTES, DEFAULT_MIN_FEE_RATE);

        // difficutly 
        let difficulty = DifficultyParams::start();

        // creating genesis block 
        let genesis_block = Block::create_genesis_block();

        // creating chain manager
        let chain_manager = ChainManager::new(&genesis_block);

        //
        let block_builder = BlockBuilder::new(miner_pub_key_hash);

        let (block_sender, block_receiver) = channel::<Block>();
        let (result_sender, result_reciver) = channel::<MinnerResult>();
        
        // spawn thread for minner
        std::thread::spawn(|| {
            let block_receiver = block_receiver;
            let result_sender = result_sender;

            for mut block in block_receiver.iter() {
                // pow of block 
                match proof_of_work(&mut block){
                    Ok(_) => {
                        result_sender.send(MinnerResult::Success(block))
                    },
                    Err(e) => {
                        result_sender.send(MinnerResult::Failed(block,))
                    }
                };
            }
        });

        // spawn thread for reciving result from minner
        std::thread::spawn(|| {
            let result_receiver = result_reciver;
        });

        Ok(Self{
            chain: chain_manager,
            tx_validator,
            mempool,
            difficulty,
            miner_pub_key_hash,
            block_builder,
            minner_block_sender: block_sender,
        })
    }

    // validate transaction and add it to mempool
    pub fn submit_transaction(&mut self, tx: Transaction) -> Result<(), NodeError> {
        self.tx_validator.validate(&tx)?; // validating transaction
        // adding transaction to mempool
        // upon adding it will return conflicting transaction 
        self.mempool.add_transaction(tx); 

        Ok(())
    }
    // single entry point for every block, mined by us or received from peer
    pub fn receive_block(&mut self, block: Block) -> Result<(), NodeError> {
        // validating block 
        
        // validating all transaction 

        // applying all transaction

        // adding it persistent store

        // adding block to ChainManager

        todo!()

    }

    // build block from mempool, do pow, then pass it to receive_block
    // returns hash of the mined block
    pub fn mine_block(&mut self) -> Result<(), NodeError> {
        // build transaction using BlockBuilder
        let prev_hash = self.chain.get_active_tip(); // prev_hash is current active tip, which will be the parent of upcoming block
        let n_bit= self.difficulty.current_difficulty_bit;

        let block = self.block_builder.build_block(&self.mempool, prev_hash, n_bit);
        
        // sending block to minner - currently minner is processing block, but it is not sending block need to implement it 
        self.minner_block_sender.send(block);

        Ok(())
    }

    

    // hash of the active chain tip
    pub fn get_tip(&self) -> Hash {
        todo!()
    }

    // full block by its hash, None if block is not known
    pub fn get_block(&self, hash: &Hash) -> Option<Block> {
        todo!()
    }

    // sum of unspent coins locked to this public key hash, in satoshis
    pub fn get_balance(&self, pub_key_hash: &Hash) -> u64 {
        todo!()
    }
}

// internal operations
impl Node {
    // apply block transactions to utxo set, save undo data and move the tip
    fn connect_block(&mut self, block: &Block) -> Result<(), NodeError> {
        todo!()
    }

    // reverse the block, remove coins it created and restore coins it spent
    fn disconnect_block(&mut self, block: &Block) -> Result<(), NodeError> {
        todo!()
    }

    // disconnect old branch until common ancestor, then connect branch of new_tip
    fn reorganize(&mut self, new_tip: Hash) -> Result<(), NodeError> {
        todo!()
    }
}

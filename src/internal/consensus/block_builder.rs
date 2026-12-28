use crate::internal::consensus::block_validator::BLOCK_SIZE_LIMIT;
use crate::internal::crypto::hashing::Hash;
use crate::internal::mempool::mempool::Mempool;
use crate::internal::primitives::block::Block;
use crate::internal::primitives::transaction::Transaction;

// version written in header of every new block
const BLOCK_VERSION: u32 = 1;

// space kept free for block header and coinbase transaction, in bytes
const RESERVED_SIZE: usize = 1000;

// it takes transactions from mempool and creates a new block
// block is not mined yet, proof of work is done after this
pub struct BlockBuilder {
    // block version, tells which rules the block follows
    version: u32,

    // miner who receives the coinbase reward
    miner_pub_key_hash: Hash,

    // max size of full block, in bytes
    max_block_size: usize,

    // space kept for header and coinbase transaction, in bytes
    reserved_size: usize,
}

impl BlockBuilder {
    // creates new block builder
    pub fn new(miner_pub_key_hash: Hash) -> Self {
        Self {
            version: BLOCK_VERSION,
            miner_pub_key_hash,
            max_block_size: BLOCK_SIZE_LIMIT,
            reserved_size: RESERVED_SIZE,
        }
    }

    // creates a block from mempool transactions and returns it
    // prev_hash = hash of current chain tip, n_bit = current difficulty
    pub fn build_block(&self, mempool: &Mempool, prev_hash: Hash, n_bit: u32) -> Block {
        // Step 1: Find how much space is left for mempool transactions.
        let available_size = self.max_block_size - self.reserved_size;

        // Step 2: Get best paying transactions that fit in this space.
        let entries = mempool.select_transactions(available_size);

        // Step 3: Block needs only transactions, so take them out of entries.
        let transactions: Vec<Transaction> = entries.into_iter().map(|entry| entry.tx).collect();

        // Step 4: Create the block.
        // Block::new adds coinbase (reward + fees) at first place and calculates merkle root
        Block::new(
            transactions,
            self.version,
            prev_hash,
            self.miner_pub_key_hash,
            n_bit,
        )
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::internal::consensus::difficulty_adjustment::INITIAL_DIFFICULTY_BITS;
    use crate::internal::mempool::mempool::DEFAULT_MAX_SIZE_BYTES;
    use crate::internal::primitives::transaction::{InputCoin, OutputCoin, COINBASE_TX_REWARD};
    use uuid::Uuid;

    const MINER: Hash = [5u8; 32];
    const PREV_HASH: Hash = [1u8; 32];

    // creates transaction that pays the given fee
    fn create_tx(fee: f64) -> Transaction {
        let input = vec![InputCoin::create(Uuid::new_v4(), 0, 1.0 + fee)];
        let output = vec![OutputCoin::create(0, 1.0, [0u8; 32])];
        Transaction::new(input, output)
    }

    #[test]
    fn empty_mempool_gives_only_coinbase() {
        let mempool = Mempool::new(DEFAULT_MAX_SIZE_BYTES, 0.0);
        let block = BlockBuilder::new(MINER).build_block(&mempool, PREV_HASH, INITIAL_DIFFICULTY_BITS);

        assert_eq!(block.body.0.len(), 1);
        assert!(block.body.0[0].is_coinbase);
        assert_eq!(block.body.0[0].output[0].value, COINBASE_TX_REWARD); // no fees
        assert_eq!(block.body.0[0].output[0].script_pub_key_2, MINER.to_vec());
    }

    #[test]
    fn block_has_transactions_and_correct_header() {
        let mut mempool = Mempool::new(DEFAULT_MAX_SIZE_BYTES, 0.0);
        let low = create_tx(1.0);
        let high = create_tx(5.0);
        mempool.add_transaction(low.clone()).unwrap();
        mempool.add_transaction(high.clone()).unwrap();

        let block = BlockBuilder::new(MINER).build_block(&mempool, PREV_HASH, INITIAL_DIFFICULTY_BITS);

        // coinbase first, then highest fee
        assert_eq!(block.body.0.len(), 3);
        assert_eq!(block.body.0[1], high);
        assert_eq!(block.body.0[2], low);

        // coinbase = reward + fees of both transactions
        assert_eq!(block.body.0[0].output[0].value, COINBASE_TX_REWARD + 6.0);

        assert_eq!(block.header.prev_hash, PREV_HASH);
        assert_eq!(block.header.n_bit, INITIAL_DIFFICULTY_BITS);
        assert_eq!(block.header.merkle_root, block.body.calculate_merkle_root());
    }

    #[test]
    fn block_respects_max_size() {
        let mut mempool = Mempool::new(DEFAULT_MAX_SIZE_BYTES, 0.0);
        let low = create_tx(1.0);
        let high = create_tx(5.0);
        mempool.add_transaction(low).unwrap();
        mempool.add_transaction(high.clone()).unwrap();

        // space for only one transaction
        let mut builder = BlockBuilder::new(MINER);
        builder.max_block_size = RESERVED_SIZE + high.size();

        let block = builder.build_block(&mempool, PREV_HASH, INITIAL_DIFFICULTY_BITS);

        assert_eq!(block.body.0.len(), 2);
        assert_eq!(block.body.0[1], high);
    }
}

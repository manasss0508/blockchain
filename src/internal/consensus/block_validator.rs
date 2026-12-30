use std::iter::chain;
use crate::internal::consensus::chain_manager::ChainManager;
use crate::internal::consensus::difficulty_adjustment::{decode_compact, DifficultyParams};
use crate::internal::consensus::error::ConsensusErr;
use crate::internal::consensus::pow::validate_hash;
use crate::internal::primitives::block::{Block, BlockBody};
use crate::internal::primitives::transaction::COINBASE_TX_REWARD;

pub const BLOCK_SIZE_LIMIT:usize = 1024 * 1024 * 2; // 1mb = 1024kb, 1kb = 1024 bytes , 2 = 2mb
const MAX_TRANSACTION_IN_BLOCK:usize = 30; // max 30 transaction will be their in block


fn verify_body(body:&BlockBody) -> Result<(),ConsensusErr> {
    if body.0.is_empty() {
        return Err(ConsensusErr::NoTransactionFound)
    }

    // check coinbase transaction
    let cb_tx = body.0[0].output[0].value;
    let total_tx_fees = body.0[1..].iter().map(|t|t.calculate_fees()).sum::<f64>();

    if cb_tx != COINBASE_TX_REWARD + total_tx_fees {
        return Err(ConsensusErr::CoinBaseRewardNotValid)
    }


    Ok(())
}

fn verify_header(block: &Block, cm: &ChainManager, da: &DifficultyParams) -> Result<(),ConsensusErr> {
    // check prev hash exist
    cm.is_hash_exist(&block.header.prev_hash)
        .ok_or("")
        .map_err(|_|{
            ConsensusErr::ParentHashNotExits
        })?;

    // check merkle
    let cal_merkle_root = block.body.calculate_merkle_root();
    if cal_merkle_root != block.header.merkle_root {
        return Err(ConsensusErr::MerkleRootNotMatched)
    }
    
    // target
    let current_target = da.current_difficulty_bit;
    if block.header.n_bit != current_target {
        return Err(ConsensusErr::DifficultyTargetNotMatched)
    }

    // pow , check if hash of block is below to target
    let (target,negative,overflow) = decode_compact(block.header.n_bit);
    let hash = block.header.hash();
    if !validate_hash(target,hash) {
        return Err(ConsensusErr::PowErr)
    }
    
    
    Ok(())
}

fn verify_block(block : &Block) -> Result<(),ConsensusErr>{
    // size is less then or equal to the limit
    let size = block.serialize_to_bin().len();
    if size > BLOCK_SIZE_LIMIT {
        return Err(ConsensusErr::BlockSizeExceeded);
    }

    Ok(())
}

pub fn block_validator(block : &Block,cm: &ChainManager, da: &DifficultyParams) -> Result<(),ConsensusErr> {

    // verify the body
    verify_body(&block.body)?;

    // verify the header
    verify_header(block,cm,da)?;

    // verify block
    verify_block(block)?;

    Ok(())
}
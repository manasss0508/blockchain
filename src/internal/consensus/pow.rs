use primitive_types::U256;
use crate::internal::consensus::difficulty_adjustment::decode_compact;
use crate::internal::consensus::error::ConsensusErr;
use crate::internal::crypto::hashing::Hash;
use crate::internal::primitives::block::Block;

// it will receive target as u32 and hash then when it check if hash is less than
pub fn validate_hash(target: U256, hash: Hash) -> bool{
    // converting hash to u256 value to compare it target
    let mut hash_value = U256::from_little_endian(&hash); //
    println!("current hash : {}, current target : {}",hash_value,target);

    // comparing both values
    if hash_value <= target {
        true
    }else {
        false
    }
}

// calculate none and do PoW
pub fn proof_of_work(block: &mut Block) -> Result<u32,ConsensusErr> {
    // initiate nonce
    let mut nonce = 0;

    // target
    let (target,negative,overflow) = decode_compact(block.header.n_bit);

    println!("{}",target);

    // start pow
    loop {
        println!("trying new nonce : {}",nonce);
        // set nonce value
        block.header.nonce = nonce;

        // calculate hash
        let hash = block.header.hash();

        // compare against target
        if validate_hash(target,hash) {
            println!(" got the nonce");
            // we got the hash, which is less then target
            break Ok(nonce)
        }

        // if u32 limit has reached
        if nonce == u32::MAX {
            break Err(ConsensusErr::NonceOverflowError)
        }
        nonce = nonce + 1;
    }
}


#[cfg(test)]
mod test {
    use crate::internal::consensus::difficulty_adjustment::{decode_compact, DifficultyParams};
    use crate::internal::consensus::pow::proof_of_work;
    use crate::internal::primitives::block::Block;
    use crate::internal::primitives::transaction::create_transactions;

    #[test]
    fn test_pow(){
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
        let mut block  = Block::new(transactions,version,prev_hash,[5u8;32],target);

        println!("{:0x}",block.header.n_bit);

        // do pow
        let result = proof_of_work(&mut block);

        println!("{:?}",result)
    }

    #[test]
    fn test_decode_compact() {

            println!("{:?}",decode_compact(0x207fffff))
    }
}
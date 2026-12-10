use primitive_types::U256;

// it calculate work done by the block
// work done by block = (2^256)/(target + 1)
pub fn calculate_block_work(target : U256) -> U256 {
    ((!target)/(target+ U256::one())) + U256::one()
}

//
pub fn calculate_accumulate_work(parent_work : U256, child_work: U256) -> U256 {
    parent_work + child_work
}
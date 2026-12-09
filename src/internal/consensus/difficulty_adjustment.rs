use primitive_types::U256;

pub const INITIAL_DIFFICULTY_BITS:u32 = 0x1e7fffff; // its difficulty at the start - btc(0x1d00ffff)
const TARGET_BLOCK_TIME:u32 = 600; //600s
const ADJUSTMENT_INTERNAL:u32 = 2016; // after 2016 block change the difficulty
const EXPECTED_TIME:u32 = TARGET_BLOCK_TIME * ADJUSTMENT_INTERNAL;


/////////////// so this difficulty part we will complete it after when we have a block chain

#[derive(Debug)]
pub struct DifficultyParams {
    pub current_difficulty_bit : u32, // it current difficulty, in compact format
}

impl DifficultyParams {

    // start the difficulty parameters
    pub fn start() -> Self {
        // at start when there will be no block in chain, except genesis block . we wll use initial difficulty
        let current_difficulty_bit = INITIAL_DIFFICULTY_BITS;

        Self{
            current_difficulty_bit
        }
        // after when there will blocks available and we will take difficulty of last block

    }

}


//
pub fn decode_compact(current_difficulty_bit: u32) -> (U256, bool, bool) {
    let exponent = current_difficulty_bit >> 24;
    let mantissa = current_difficulty_bit & 0x007fffff;
    let negative = mantissa != 0 && (current_difficulty_bit & 0x00800000) != 0;

    let mut overflow = false;

    let target = if exponent <= 3 {
        U256::from(mantissa >> (8 * (3 - exponent)))
    } else {
        // Bitcoin's overflow conditions for compact targets.
        overflow = mantissa != 0
            && (
            exponent > 34
                || (mantissa > 0xff && exponent > 33)
                || (mantissa > 0xffff && exponent > 32)
        );

        U256::from(mantissa) << (8 * (exponent - 3))
    };

    (target, negative, overflow)
}

pub fn encode_compact(target: U256) -> u32 {
    if target.is_zero() {
        return 0;
    }

    let size = ((target.bits() + 7) / 8) as u32;

    let mut compact: u32;

    if size <= 3 {
        compact = target.low_u32() << (8 * (3 - size));
    } else {
        let shifted = target >> (8 * (size - 3));
        compact = shifted.low_u32();
    }

    // If the mantissa's sign bit is set, shift right
    // and increase the exponent.
    if compact & 0x00800000 != 0 {
        compact >>= 8;
        compact |= 0x01000000;
    }

    compact |= size << 24;

    compact
}

//
fn calculate_actual_timespan(){

}

//
fn calculate_new_target() {}

//
fn calculate_new_work_required(){}




#[cfg(test)]
mod test {
    use crate::internal::consensus::difficulty_adjustment::{decode_compact, encode_compact,DifficultyParams};

    #[test]
    fn test() {
        let params = DifficultyParams::start();
        println!("params : {:?}",params);
        println!(" current target {:064x}",params.current_difficulty_bit);

        let (target, negative, overflow) = decode_compact(params.current_difficulty_bit);
        println!("Target: {:064x}", target);
        println!("Negative: {}", negative);
        println!("Overflow: {}", overflow);

        let encoded = encode_compact(target);
        println!("Encoded bits: {:08x}", encoded);
    }
}
use std::collections::HashMap;
use uuid::Uuid;
use crate::internal::{crypto::hashing::Hash, transaction::coin::{OutputPoint, UnspentCoin}};

type BlockId = [u8;32];
pub struct UndoData {
    pub block_id : BlockId,
    pub spent_utxo : Vec<UnspentCoin>
}

// represent UTXO
#[derive(Debug)]
pub struct GlobalUtxoSet{
    set : HashMap<OutputPoint,UnspentCoin>
}

impl GlobalUtxoSet {
    // start new GlobalUtxoSet with no coins
    pub fn init() -> Self {
        Self {
            set: HashMap::new(),
        }
    }

    // it check if unspent coin is present, it present then returns true, else return false
    pub fn is_coin_included(&self,out_point:&OutputPoint) -> bool {
        self.set.contains_key(&out_point)
    }

    // add coin to set
    pub fn add(&mut self, coin: UnspentCoin) -> Result<(),()>{
        // checking if coin already exits
        let res = self.is_coin_included(&coin.out_point);

        // add coin to set
        if !res { // coin not exits in set, so we can add
            self.set.insert(coin.out_point.clone(),coin);
            Ok(())
        }else {
            Err(()) // coin exits in set we cant Add
        }
    }

    pub fn get(&self,out_point:&OutputPoint) -> Option<&UnspentCoin> {
        self.set.get(&out_point)
    }

    // remove coin from set
    pub fn remove(&mut self, out_point:&OutputPoint) -> Result<UnspentCoin,()> {
        if let Some((o,c)) = self.set.remove_entry(&out_point) {
            Ok(c)
        } else {
            Err(())
        }
    }
}
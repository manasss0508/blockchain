use std::collections::HashMap;
use uuid::Uuid;
use crate::internal::transaction::coin::UnspentCoin;

// represent UTXO
#[derive(Debug)]
pub struct GlobalUtxoSet{
    set : HashMap<(Uuid,u32),UnspentCoin>
}

impl GlobalUtxoSet {
    // start new GlobalUtxoSet with no coins
    pub fn init() -> Self {
        Self {
            set: HashMap::new(),
        }
    }

    // it check if unspent coin is present, it present then returns true, else return false
    pub fn is_coin_included(&self,tx_id: Uuid, index: u32) -> bool {
        self.set.contains_key(&(tx_id,index))
    }

    // add coin to set
    pub fn add(&mut self, coin: UnspentCoin) -> Result<(),()>{
        // checking if coin already exits
        let res = self.is_coin_included(coin.tx_id,coin.index);

        // add coin to set
        if !res { // coin not exits in set, so we can add
            self.set.insert((coin.tx_id,coin.index),coin);
            Ok(())
        }else {
            Err(()) // coin exits in set we cant Add
        }
    }

    pub fn get(&self,tx_id: Uuid,index:u32) -> Option<&UnspentCoin> {
        self.set.get(&(tx_id,index))
    }

    // remove coin from set
    pub fn remove(&mut self, tx_id: Uuid, index: u32) -> Result<(),()> {
        if let Some(_) = self.set.remove_entry(&(tx_id,index)) {
            Ok(())
        } else {
            Err(())
        }
    }
}
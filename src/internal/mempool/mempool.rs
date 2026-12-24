use std::collections::HashMap;
use uuid::Uuid;
use chrono::{DateTime,Utc};
use crate::internal::mempool::error::MempoolError;
use crate::internal::primitives::transaction::Transaction;

// Max total size of all txs in the mempool, in bytes (300 MB).
const DEFAULT_MAX_SIZE_BYTES: usize = 1024 * 1024 * 300; // 1kb -> 1000kb -> 1mb -> 300mbc

// Lowest fee rate we accept, in satoshis per byte.
const DEFAULT_MIN_FEE_RATE: u64 = 1;

// Transactions older than this are dropped (2 weeks, in seconds).
const DEFAULT_EXPIRY_SECS: u64 = 14 * 24 * 60 * 60;

// transaction id
type TxID = Uuid;

// reference to unspent coin in UTXO set
#[derive(Hash, Eq, PartialEq)]
struct UnspentCoinRef{
    tx_id: TxID,
    index: u32,
}

#[derive(Debug, Clone)]
pub struct MempoolEntry {
    pub tx:Transaction,
    pub txid: TxID,
    // Fee in satoshis.
    pub fee: u64,
    // Size in bytes.
    pub size: usize,
    // Fee per byte (fee / size). This is what miners care about.
    pub fee_rate: u64,
    // Unix timestamp (seconds) when it entered the mempool.
    pub added_at: usize,
}

pub struct Mempool {
    // All transactions, looked up by txid.
    transactions: HashMap<TxID, MempoolEntry>, // txid -> mempool entry

    // Lets us spot conflicts (double-spends) instantly.
    // it maps UTXO(output of old transaction) to transaction spending it now
    spent_outputs: HashMap<UnspentCoinRef, TxID>,

    // Sum of the sizes of all txs, in bytes.
    total_size: usize,

    max_size: usize, // max size of mempool
    min_fee_rate: u64,
    expiry_secs: u64,
}


impl Mempool {
    // creates new mempool
    pub fn new(max_size: usize, min_fee_rate: u64) -> Self {
        Mempool {
            transactions: HashMap::new(),
            spent_outputs: HashMap::new(),
            total_size: 0,
            max_size,
            min_fee_rate,
            expiry_secs: DEFAULT_EXPIRY_SECS,
        }
    }

    // add transaction to mempool
    pub fn add_transaction(
        &mut self,
        tx: Transaction,
    ) -> Result<Vec<TxID>, MempoolError> {
        let txid = tx.tx_id;

        // Step 1: checking if tx exist in mempool
        if self.transactions.contains_key(&txid) {
            return Err(MempoolError::AlreadyExists);
        }

        // Step 2: Work out the fee and fee rate.
        let fee = tx.calculate_fees();
        let size = tx.size().max(1); // avoid dividing by zero
        let fee_rate = fee / size as u64;

        // Step 3: Does it pay enough?
        if fee_rate < self.min_fee_rate {
            return Err(MempoolError::FeeTooLow { fee_rate, min_fee_rate: self.min_fee_rate });
        }

        // Step 4: Does it conflict with something already in the mempool?
        let conflicts = self.find_conflicts(&tx);
        if !conflicts.is_empty() {
            // if current tx in not greater then conflict, so we cant add it
            self.check_replacement(fee, fee_rate, &conflicts)?;
        }

        // Step 5: Make room if full (only by evicting cheaper txs).
        // The txs we're replacing will free their space, so count that too.
        let freed: usize = conflicts.iter().map(|id| self.transactions[id].size).sum(); // sum of size of all conflicts
        if self.total_size - freed + size > self.max_size { //
            // space required to fit tx in pool = size - freed
            self.evict_until_fits(size.saturating_sub(freed), fee_rate, &conflicts)?;
        }

        // Step 6: All checks passed. Remove what it replaces, then insert it.
        for old_txid in &conflicts {
            self.remove_transaction(old_txid);
        }

        let entry = MempoolEntry {
            tx,
            txid,
            fee,
            size,
            fee_rate,
            added_at: Utc::now().timestamp() as usize,
        };
        self.insert_entry(entry);

        Ok(conflicts)
    }

    // Store an entry and update the indexes.
    fn insert_entry(&mut self, entry: MempoolEntry) {
        // first adding inputs to spent_output to track utxo, for next transaction to check for conflict
        for input in &entry.tx.input {
            let utxo_ref = UnspentCoinRef{
                tx_id: input.out_point.tx_id,
                index: input.out_point.index
            };

            self.spent_outputs.insert(utxo_ref,entry.txid);
        }
        self.total_size += entry.size;
        self.transactions.insert(entry.txid, entry);
    }

    // Mempool txs that spend any of the same coins as `tx`.
    fn find_conflicts(&self, tx: &Transaction) -> Vec<TxID> {
        let mut conflicts = Vec::new();
        for input in &tx.input {
            let utxo_ref = UnspentCoinRef{
                tx_id: input.out_point.tx_id,
                index: input.out_point.index
            };
            if let Some(other) = self.spent_outputs.get(&utxo_ref) {
                if !conflicts.contains(other) {
                    conflicts.push(*other);
                }
            }
        }
        conflicts
    }

    // for checking is any replacement available for tx,
    //   1. pay a higher fee rate than each tx it replaces, and
    //   2. pay a higher total fee than all of them combined.
    // if it exits, then we cant add tx in mempool
    fn check_replacement(
        &self,
        new_fee: u64,
        new_fee_rate: u64,
        conflicts: &[TxID],
    ) -> Result<(), MempoolError> {
        let mut total_old_fee = 0;

        // it will check current tx fees, with conflicts.
        // if current tx is greater then every conflict we add it to mempool.
        for old_txid in conflicts {
            let old = &self.transactions[old_txid];
            if new_fee_rate <= old.fee_rate {
                return Err(MempoolError::ConflictNotReplaced(*old_txid));
            }
            total_old_fee += old.fee;
        }

        if new_fee <= total_old_fee {
            return Err(MempoolError::ConflictNotReplaced(conflicts[0]));
        }
        Ok(())
    }

    // remove cheap transaction for making space, needed = size that need to freed - up
    fn evict_until_fits(
        &mut self,
        needed: usize,
        new_fee_rate: u64,
        protected: &[TxID], // conflicting tx, we need to keep it in mempool. expect it we can remove other
    ) -> Result<(), MempoolError> {
        // Cheapest first.
        let mut candidates: Vec<(u64, TxID)> = self
            .transactions
            .values()
            .filter(|e| !protected.contains(&e.txid))// get all tx that are not conflicting
            .map(|e| (e.fee_rate, e.txid))
            .collect();
        candidates.sort_by_key(|(rate, _)| *rate);

        // First check it's possible, so we don't evict anything for nothing.
        let mut to_evict = Vec::new();
        let mut free_space = self.max_size.saturating_sub(self.total_size);
        for (rate, txid) in candidates {
            if free_space >= needed {
                break;
            }
            if rate >= new_fee_rate {
                return Err(MempoolError::MempoolFull);
            }
            free_space += self.transactions[&txid].size;
            to_evict.push(txid);
        }
        if free_space < needed {
            return Err(MempoolError::MempoolFull);
        }

        for txid in to_evict {
            self.remove_transaction(&txid);
        }
        Ok(())
    }

    // Remove one transaction. Returns it if it was there.
    pub fn remove_transaction(&mut self, txid: &TxID) -> Option<MempoolEntry> {
        // removing transaction from all transaction
        let entry = self.transactions.remove(txid)?;

        // removing tx inputs from, spen_outputs
        for input in &entry.tx.input {
            let previous_output = UnspentCoinRef {
                tx_id: input.out_point.tx_id,
                index: input.out_point.index,
            };
            
            // Only remove the index entry if it still points to this tx.
            if self.spent_outputs.get(&previous_output) == Some(txid) {
                self.spent_outputs.remove(&previous_output);
            }
        }
        self.total_size -= entry.size;
        Some(entry)
    }
}


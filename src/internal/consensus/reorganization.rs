

/*
1. at the creation of block, it will take current tip (head point of blockchain) as parent hash
2. for example if 2 blocks start processing at same time, both block will have same tip as their parent
3. now block-1 completed and got added to the chain
4. now block-2 completed and so it get added to chain, because both block has same parent it will create fork point
5. find_best_chain() based most accumulate work it will select chain with most work, new lip will be then that chain
6. other chain will become stale, and transactions in blocks of that will again validate against UTXO
7. if those transaction are still valid they will go to mempool
8. otherwise those transaction will get reverted into UTXO
*/
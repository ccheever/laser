## For the lead

Arrival now uses RcWaiting and RcRetainedDraw from types.lsrk.
The private shelf index calls the existing game-data AVL operations
in the production join. The adapter borrows rc_index_new and
rc_index_need from storage, the registration and pending hooks from
producer and the existing lease and mirror paths from records.

The supplied brief and wc -l count 2,502 physical lines. The shared
inventory counts 2,509. The root manifest check stops first at
game/render-core/src/faults.rs (237 in values vs 238 in inventory).
Please align inventory.csv and the totals in oracle/join.py with the
physical counts used by the group briefs. The local integration uses
the unchanged join function with the order in GROUPS.tsv.

Please include arrival/mutation-survivors.tsv in the root survivor
ledger on integration. Include the new arrival symbols from the
bypass report in oracle/adapter/required.tsv.

Bun is absent here. Stock and adapter both fail the same unmodified
every_test_file_is_registered case. The local comparison requires a
successful Bun check where installed and retains the missing-tool
diagnostic for both runs otherwise.

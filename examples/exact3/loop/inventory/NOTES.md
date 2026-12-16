## For the lead

Remove the ten inventory rows in the top-level ledger when merging
inventory/coverage.csv. No shared type change requested.

Stage the 16-word TOML reader, fields, number and text from snapshot
007 as the joined base module. The lead's vendor/toml/reader.lsrk
already uses that stride. No new type needed. Operation 3 has two
synchronous calls. lo_inventory_graph takes lock text, TOML scratch
(events and text), key bytes and u32 rows. -1 rejects a lock and -2
asks for more storage. On success retain keys and rows and the returned
node count. Each four-word row contains key start, key length, first
edge word and edge count. Targets are node indices. lo_inventory_project
takes that count, rows and keys, then name bytes and packed spans,
one scratch byte per node and a destination. Retry with the returned
byte count if short. A negative result rejects an invalid loan.

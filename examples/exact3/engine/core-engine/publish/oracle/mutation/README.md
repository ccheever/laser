# Mutation evidence

Run kmutate on each top-level K file in this group with
`--root . --run '/bin/bash check.sh k'`. The default seed samples
40 edits per file. The initial samples found one surviving publish
edit and seven surviving publisher edits. The second publisher sample
refused all 40. The second publish sample after adding covered-header
diffing accepted bypass of the capacity check. The new probes vary
each output capacity independently. The batch generator also seeds
this exact edit. These samples do not establish exhaustive coverage.

publisher-fast.tsv sampled the reordered source after optimization
and the checked payload copy. Three faults survived. The probes now
admit an exact maximum child offset and count, shorten each comparison
destination and move a child with the generation word set. The last
two samples in publisher-final.tsv and publish-final.tsv refused all
40 edits each with zero timeouts. There are no known survivors on
the final files. Only the group implementations are sampled. The
vendor sources are unchanged dependency snapshots.

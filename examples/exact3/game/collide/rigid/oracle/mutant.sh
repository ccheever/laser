#!/bin/bash
set -eu
cat $(cat modules) oracle/guards.lsrk oracle/state.lsrk oracle/replay.lsrk >mut.lsrk
cat >>mut.lsrk <<'K'
@export_abi
pub fn rg_packet(data: Slice[u8]) -> bool:
	facets fuel
	return rg_replay(data) and test_rg_guards()
K
"$LASER" build mut.lsrk --dev --lean --emit-abi mabi >/dev/null
clang -std=c11 -ffp-contract=off -O0 -Imabi oracle/mutant.c mabi/mut.c -lm -o mutant
cat oracle/harvest.txt oracle/vectors.txt | ./mutant

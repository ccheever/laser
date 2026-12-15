# Contract lowering locales audit response

The independent review of f871cbfb9 confirmed all six source files at
rung 3. It found two surviving mutations, variable slice comparisons
and stale evidence. The changes below are in 0b10b07c1, on top of
integration commit 3b5476346. There was no reported wrong answer in
the unmodified implementation.

## 1. Unicode and transform key boundaries

The audit calls these M13 and M14. The corresponding guards are at
lines 113 and 117 in this checkout of direction.lsrk. Both guards
already agree with ICU. The original replay missed equality at ASCII
65. The new rows come from the Rust oracle in oracle/vectors.rs.

| Guard | Below A | At A | Above A |
|---|---|---|---|
| Unicode key, second byte | `ar-u-c9-gregory` and `ar-u-c@-gregory` false | `ar-u-cA-gregory` true | `ar-u-cB-gregory` true |
| Unicode key with leading digit | `ar-u-19` and `ar-u-1@` false | `ar-u-1A` true | `ar-u-1B` true |
| Transform key, first byte | `ar-t-90-foo` and `ar-t-@0-foo` false | `ar-t-A0-foo` true | `ar-t-B0-foo` true |

The digit reaches the key guard. The byte immediately below A, @,
is rejected earlier as non-alphanumeric. The other four new vectors
vary the second byte of the transform key. The grammar in
oracle/generated.rs also draws from the boundary tokens. The full
check now injects the exact two mutations into separate K copies and
requires a failing direction test for each.

## 2. Variable needles

The two production comparisons use foundation's cl_same, which checks
length and calls the explicit byte loop in base_compare. Format records
pass only the bytes of the just-written record. The replay compares
diagnostic bytes, single records and batches with an independent loop
in cl_locales_test_bytes. This covers the reported helper and two
additional variable needles. All remaining eq_at calls in the group
take byte literals. Whole-record comparisons and the one-byte-short
tests exercise the length and output boundaries.

## 3. Evidence and base snapshot

The group has no private copy listed in STALE-BASE.tsv. It uses the
lead's vendor/base. The check compares all 19 shared K files, including
the nested remainder module, against the published snapshots. It
prints the newest matching version for each and records the matches in
evidence.json. All matched 006. An edited number.lsrk and an older
text.lsrk were rejected in scratch. The check uses Cargo's artifact
messages and disables release LTO for the standalone Rust drivers.

The previous evidence described the older foundation join. The new
join verifies with 750 of 1,243 sites certified on 9d7587d8. The 493
other sites retain their runtime checks. Compared with the previous
group evidence, base_exact has two additional arithmetic checks and
cl_locales_is has one fewer slice check. All six coverage paths appear
only in this group's ledger. The lead has removed the duplicate rows.

## Reproduction results

In two isolated copies I applied one audit mutation at a time and
ran `./check.sh replay`. M13 exited 1 with
`FAIL test_cl_locales_rtl_20`. M14 exited 1 with
`FAIL test_cl_locales_rtl_30`. The built-in fault6 and fault7 checks
independently failed the same tests. The unchanged replay passed
147 batches on optimized native, ASan/UBSan, Pilot and Wasm.

The fresh kmutate runs sampled 40 changes in each implementation file
with zero timeouts. Of 320 edits, 315 failed. The five survivors are
formats lines 45 and 106, direction lines 29 and 104, and intersect
line 36. Each has a reason in mutation-survivors.tsv. The extra
projection entry records a previous sample. This sweep did not sample
that edit. The static data modules have no executable branches.

## Full check from the archive

I ran `./check.sh`, `env -u RUST_TREE ./check.sh k-only` and
`./check.sh bench` in a git archive of 0b10b07c1 on Linux x86-64.
LANE and LANE_ROOT were unset. All 55 archived files kept their
original hashes. The native and Wasm builds passed without Rust.
I verified the source, compiler and vector hashes in the regenerated
evidence against the working checkout. The joined K digest starts
with `c01464f42709`.

The adapter matched 819 vectors and detected all 19 omitted calls.
All 19 million generated entry comparisons and one million projection
checks passed. The full check detected all 23 targeted edits. The
unmodified suites passed 205 lower and 177 dependent tests, then all
three operand-limit and both origin-model tests. No result or coverage
discrepancy remains from the review. macOS arm64 was not run here.

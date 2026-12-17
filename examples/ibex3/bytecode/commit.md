# When is a store worth skipping?

[LLP 0047.010.002](../../../llp/0047.010.002-machine-results.rfc.md#revision)
tests a change to an Ibex3 liveness solver on a frozen compiler.
The experiment keeps the original four-word columns, caller,
validation, pass cap, work limit, ownership checks and Rust controls.
See [the baseline](adjacent.md#reproduce) for the exact toolchains,
hardware and process setup. Use a local Ibex3 `3b2d0647` source
checkout as `IBEX3`. Both paths must be absolute. Run at the
Laser root with the built Lean checker and LLVM tools on PATH.

## Reproduce

```sh
work=$(mktemp -d)
export RUSTUP_TOOLCHAIN=1.100.1
export LASER_LEAN_CHECK="$PWD/lean/LaserCheck/.lake/build/bin/laser-lean-check"
cargo build --offline --release --bin laser
cargo test --offline -p laser-cli --bin laser carries_on_the_second_pass
cargo test --offline -p laser-cli --bin laser lean_machine_updates -- --ignored --nocapture
export IBEX3 work
PYTHONPATH="$PWD/examples/ibex3/bytecode" python3 -B - <<'PY'
from pathlib import Path
import os, subprocess
from borrowed import alt, engine, region_cases, cases
w,root = Path(os.environ["work"]),Path(os.environ["IBEX3"])
os.chdir(w)
libs = engine(root)
apps = [w/(name+".ibc") for name in alt.APPS]
for app in apps:
    subprocess.run([libs["ibex3c"],root/f"bench/apps/{app.stem}.tsx","-o",app],check=True)
region_cases(w,root,libs,apps)
cases(w)
PY
LASER_CASES="$work/all.cases" cargo test --offline -p laser-cli --bin laser \
    direct_update_replay -- --ignored --nocapture
sed -n '47,325p' "$work/solver.cases" > "$work/mini"
sed -n '326,521p' "$work/solver.cases" > "$work/dashboard"
for app in mini dashboard
do
    awk '$7 > $9 && $9 > 0' "$work/$app" > "$work/$app.budget"
    LASER_CASES="$work/$app.budget" cargo test --offline -p laser-cli --bin laser \
        count_store_decisions -- --ignored --nocapture
done
for arm in reordered conditional delayed compare_writes
do
    LASER_ENTRY_FIELDS="$arm" LASER_IBEX3="$IBEX3" LASER_PAIRS="$work/$arm.csv" \
        cargo test --offline -p laser-cli --bin laser measured_construction -- --ignored --nocapture
    python3 -B examples/ibex3/bytecode/adjacent.py --csv "$work/$arm.csv"
done
```

[region_cases.rs](region_cases.rs) emits 46 special cases before
the 279 Mini and 196 Dashboard prefixes on this revision. Take the
final call with a budget strictly greater than its nonzero answer for
each function. Verify counts 66 and 47. There is one each here.
These are model visit counts, independent of timing. Suppression
eliminates two 32-byte stores per skipped update. It changes neither
the row count nor the read of the old output.

[The native test](commit_tests.rs) requires the 749-case corpus
in `LASER_CASES`. It appends the [sixteen new cases](commit.cases).
The standalone `carries_on_the_second_pass` test uses just those sixteen.
The full native replay includes both timing controls and verifies
the BLAKE3 of the combined cases. The SHA-256 for the
combined inputs was
`8ce67c68995fef8ed8f627935c2efc3e3661b8bc353e8536740a946c3b841439`.
Each expected edit and return is checked. The initial replay
used the earlier contract with a packed `thin` sibling. The
reproduction uses the benchmark's four-word sibling. Replacing
that unused sibling preserves the `checked` path source but changes
the enclosing source and C caller digests. All five direct leaves,
resource digests, steps and results matched. The frozen compiler
also replayed the conditional body with the benchmark source and
matched all those fields and the new caller digest. Rebuilding
with the changed CLI tests changes the compiler fingerprint.

Measured construction uses the original 749 fixtures and the
existing per-prefix and integrated checks. The new Lean test independently replays the
direct image of [dense](adjacent.lsrm), [reordered](reordered.lsrm),
[conditional](conditional.lsrm) and both controls. The test assembles one Lean
input per listing, using the embedded loader for the credit
declarations. `Refute.lean` is shared by all five. `Mutations.lean` is a
fragment of the conditional input. Neither is linked.

## Comparisons

Read [the paired design](adjacent.md#read-the-comparisons) with
the following replacements for `old` and `rust`. Each pair is
right divided by left. For `compare_writes`, `always` has the
conditional program's instructions except for word 87. The
non-first equal-row branch targets the immediately following store.
`delayed` removes the seven test instructions and leaves both stores
at the end. [Both controls](caller_bench.rs) have pinned identities.
The [matched Rust change](authored.py) adds the same logical
predicate at source. There is no demand on the Rust instructions.

| Pairs | Left K | Right K | Rust source writes |
| --- | --- | --- | --- |
| [reordered](reordered.csv) | adjacent | reordered | always |
| [conditional](conditional.csv) | reordered | conditional | first or changed |
| [delayed](delayed.csv) | reordered | delayed | always |
| [compare_writes](compare_writes.csv) | always | conditional | first or changed |

The [allocation counts and peak requested bytes](adjacent_repeat.memory)
matched exactly in all four counting runs. `rows` excludes already
prepared storage. `live` includes the builder and result conversion.
Neither covers the entire application. Original Rust is the real
private liveness implementation at release settings exposed by an
isolated hook. Tuned, matched and specialized Rust are experiments.

## Paired estimates

[adjacent.py](adjacent.py) reports separate median ratios with
descriptive 95% intervals, resampling processes 10,000 times.
Below are both link orders for the conditional comparison and
the K controls. The CSV files also include uncapped and repeated
candidate measurements.

| Run | App | Control | Normal | Reverse |
| --- | --- | --- | --- | --- |
| reordered | dashboard | live_old | 1.0130 [1.0050,1.0278] | 1.0093 [0.9990,1.0106] |
| reordered | dashboard | rows_old | 1.0339 [1.0267,1.0409] | 1.0248 [1.0169,1.0295] |
| reordered | mini | live_old | 1.0082 [1.0054,1.0226] | 1.0163 [1.0103,1.0206] |
| reordered | mini | rows_old | 1.0351 [1.0224,1.0401] | 1.0422 [1.0213,1.0502] |
| conditional | dashboard | live_noise | 1.0004 [0.9955,1.0017] | 0.9995 [0.9980,1.0006] |
| conditional | dashboard | live_old | 1.0154 [1.0125,1.0188] | 1.0158 [1.0129,1.0180] |
| conditional | dashboard | live_original | 0.8191 [0.8087,0.8335] | 0.8106 [0.7947,0.8165] |
| conditional | dashboard | live_rust | 0.8875 [0.8816,0.8942] | 0.8827 [0.8793,0.8852] |
| conditional | dashboard | live_specialized | 1.1663 [1.1590,1.1783] | 1.1736 [1.1717,1.1930] |
| conditional | dashboard | live_tuned | 1.0669 [1.0614,1.0727] | 1.0693 [1.0657,1.0732] |
| conditional | dashboard | live_uncapped | 1.0813 [1.0793,1.0866] | 1.0745 [1.0728,1.0935] |
| conditional | dashboard | rows_noise | 0.9985 [0.9937,1.0010] | 1.0017 [0.9977,1.0041] |
| conditional | dashboard | rows_old | 1.0775 [1.0372,1.0960] | 1.0749 [1.0684,1.0798] |
| conditional | dashboard | rows_rust | 0.6103 [0.6010,0.6240] | 0.6053 [0.6036,0.6367] |
| conditional | dashboard | rows_tuned | 1.5194 [1.4945,1.5218] | 1.4859 [1.3989,1.5061] |
| conditional | dashboard | rows_uncapped | 1.5689 [1.5561,1.5882] | 1.5584 [1.5215,1.5771] |
| conditional | mini | live_noise | 0.9998 [0.9987,1.0035] | 0.9973 [0.9947,0.9992] |
| conditional | mini | live_old | 1.0184 [1.0132,1.0211] | 1.0141 [1.0127,1.0324] |
| conditional | mini | live_original | 0.8133 [0.8066,0.8191] | 0.8172 [0.8103,0.8256] |
| conditional | mini | live_rust | 0.8902 [0.8886,0.8969] | 0.8811 [0.8781,0.8865] |
| conditional | mini | live_specialized | 1.1725 [1.1595,1.1825] | 1.1560 [1.1289,1.1611] |
| conditional | mini | live_tuned | 1.0654 [1.0563,1.0716] | 1.0660 [1.0603,1.0683] |
| conditional | mini | live_uncapped | 1.0763 [1.0703,1.0793] | 1.0716 [1.0681,1.0750] |
| conditional | mini | rows_noise | 0.9988 [0.9972,1.0021] | 0.9951 [0.9918,1.0001] |
| conditional | mini | rows_old | 1.0633 [1.0508,1.0977] | 1.0841 [1.0742,1.0880] |
| conditional | mini | rows_rust | 0.6114 [0.6066,0.6231] | 0.6093 [0.6037,0.6276] |
| conditional | mini | rows_tuned | 1.4107 [1.3878,1.5106] | 1.4847 [1.4739,1.4914] |
| conditional | mini | rows_uncapped | 1.4605 [1.4351,1.5411] | 1.5266 [1.4657,1.5373] |
| delayed | dashboard | live_old | 1.0010 [0.9960,1.0049] | 0.9955 [0.9884,1.0045] |
| delayed | dashboard | rows_old | 0.9910 [0.9882,0.9965] | 0.9860 [0.9814,0.9886] |
| delayed | mini | live_old | 0.9983 [0.9940,1.0030] | 0.9942 [0.9904,1.0008] |
| delayed | mini | rows_old | 0.9918 [0.9845,0.9996] | 0.9874 [0.9827,0.9903] |
| compare_writes | dashboard | live_old | 1.0045 [0.9967,1.0106] | 1.0087 [1.0057,1.0110] |
| compare_writes | dashboard | rows_old | 0.9877 [0.9815,0.9938] | 1.0542 [1.0526,1.0565] |
| compare_writes | mini | live_old | 0.9953 [0.9825,0.9991] | 1.0076 [1.0046,1.0091] |
| compare_writes | mini | rows_old | 0.9739 [0.9622,0.9875] | 1.0553 [1.0425,1.0586] |

## Run identities

Frozen release binary SHA-256
`d354b8b2efa21c694c50e291f3ce62cbb9096724f27f91c2bc38e78617fd4d70`.
Each group names the CSV SHA-256, the two direct leaves by BLAKE3
and the [driver input digests](authored.py) including the generated
Rust, assembly, C, cases and command options. These digests identify
specific runs. They are not portable build guarantees.

```text
reordered.csv c846a07d0f5748feac1a292c3562ee4858aec07a5102e5efc6a4369aa2a3995f
authored = reordered, direct BLAKE3 2ce4b5373f0b419236942256964dc72f2c528db0b425e1cb5be25ae66315cf5a
incumbent = adjacent, direct BLAKE3 9b2fc313353d94a33b7e2926ff6c7ea8944cb70e3dd14ecdc3a16e9b3cde0524
trial inputs normal 59852f3953cd1c06d3892c75274fdeb4dfc3b9c55366405db8b5954ece46bf0c
trial inputs reverse 937eaecb267f147a4eb4090f7811eb1fc1e83313e65edbaf4ac36ba32486a18a
trial inputs memory 82bf8cd5ad5877472a52ea858611c497fd950e8aff365810f634f31e9c2bd865
conditional.csv 5d6f192fa2a7f7e4ec8137f7ecc0228e080c1d8cc8fc3b2fd7efb20084faba58
authored = conditional, direct BLAKE3 5e084f5ebdfed716a5eb56f33c71044b0727882d90f2704ecfa8ce8f67ec379e
incumbent = reordered, direct BLAKE3 2ce4b5373f0b419236942256964dc72f2c528db0b425e1cb5be25ae66315cf5a
trial inputs normal dc84307114143982901da05a9c27eae93483c9868d149a522632d2a7ea96824f
trial inputs reverse 7ff55faa6af4cd9886450be55e0ddb45dc4e1557bb7b67278817d1cb38afb182
trial inputs memory 180f12c33586a09eb202e4a6cb24622631ee1fd1ccc95f478532f9837777f696
delayed.csv db0a0867a308dad30a667a560cdf108e1563ccaa2c697c62973a5f8e5f10743a
authored = delayed, direct BLAKE3 10862f03416b7ea6ed38776665445d3bcdaffb52c0f5cb672978c8b636a78ff5
incumbent = reordered, direct BLAKE3 2ce4b5373f0b419236942256964dc72f2c528db0b425e1cb5be25ae66315cf5a
trial inputs normal 633a15e12c82eec7c036c695b89bfaaf7d5fc983da4b1bc6b53cd267dc2689f4
trial inputs reverse dc57de9db3c49eb9cbb1ab5ff04bade41089518b3dd55e7b0260270c58bcafbe
trial inputs memory e110e06bd22ae76f3a00b421bb8b5329de69e7cd64d42c2239c2346c50997b3a
compare_writes.csv 8a758606b0af4dcdce20b0e213f9da5410b56f1ea5a858e1bad001eb494cf356
authored = conditional, direct BLAKE3 5e084f5ebdfed716a5eb56f33c71044b0727882d90f2704ecfa8ce8f67ec379e
incumbent = always, direct BLAKE3 7430b7f14f53368523d421fb4faf1e63e10dc3bfb0807c8ecb9360df55881f61
trial inputs normal ab26413c93c08dd4f1c5b9318c41192b87c05d8f0076b6e53dd8bc12a3bb0375
trial inputs reverse 5b0a0dafd786ba0d0ffaf0f524def63f8986760375e4eeaa03bc56be783cf263
trial inputs memory 77103ef871e001f231887a285bc307ce069dbeb60517d330a668742ed3965170
```

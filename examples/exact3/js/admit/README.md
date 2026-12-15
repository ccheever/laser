# exact-js-admit in Laser K

Experimental port of Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
Shipping Rust remains the reference. One synchronous call borrows validated
UTF-8 source and exclusive scratch and destination buffers. K allocates
token slots, cooked text, parse stacks and report space within those
loans. The caller owns their backing and releases it. No state escapes
except a completed report and optional rewritten text. While a call is
in progress the adapter retains K's continuation across buffer growth.
A trap invalidates all unpublished work.

| Rust public interface | K counterpart and owner |
|---|---|
| ModuleOrigin (AppAuthored, NodeModules) | Caller passes origin 0 or 1. |
| GrantedCapabilities { clock, timers, crypto_random }, Default | Caller passes grants bits 1, 2, 4. Zero grants nothing. |
| Disposition (AdmittedGuardedProbe, AdmittedBridgedE14, AdmittedLazyTrap, Refused) | K emits tags 0, 1, 2, 3 respectively. |
| Finding { symbol, line, byte_start, byte_end, in_function, shorthand_key, disposition, reason } | K writes a variable length record with owned UTF-8 symbol and reason, one-based line, half-open source offsets, flags and tag. |
| AdmissionReport { findings, admitted_traps, bridged_e14, guarded_probes } | K writes counts and an ordered stream. Stable selection by tag gives each list in Rust order. Caller retains the published bytes. |
| AdmissionReport::passed, ::passed_after_trap_rewrite | ja_passed and ja_passed_after_trap_rewrite on list counts. K also publishes both results in the header. |
| admit_source | ja_admit_source, K validates inputs, lexes, analyzes and publishes the report. |
| admit_and_rewrite_traps | ja_admit_and_rewrite_traps, K returns the report and appends rewritten source only on success. |

Value copies and equality use the corresponding fields. Rust debug
formatting is outside the application interface. Rust under oracle/ is
test scaffolding only.

## Reproduce

Set `LASER` and `LASER_LEAN_CHECK` to the pinned executables and
`CARGO_TARGET_DIR` and `LASER_CACHE_DIR` to writable build directories.
Run these commands in this directory or invoke the script by path.
The K-only build requires no Rust tree. The full check and benchmark use
`RUST_TREE` pointing at the Exact3 root. In a Git checkout it defaults to
a sibling directory named rust. Set `K_PIN` to the provisioned compiler
commit for the full run. The check uses Bash, Python 3.9+,
Node, Clang, rustc 1.100.1 and Cargo with the locked registry packages
cached locally. The benchmark uses wait4 for each process and converts
Linux KiB or macOS bytes to bytes. It checks both result digests before
reporting raw pairs for the shorthand, 4 MiB module and large whitespace
rewrite workloads.

```bash
./check.sh k
./check.sh
./check.sh bench
```

The output directory printed at startup holds the run's artifacts.
A successful full run writes `$CARGO_TARGET_DIR/js-admit-check/evidence.json`.
The [committed evidence](evidence.json) is a snapshot from a successful run. A run never
rewrites tracked files. [prepare.py](oracle/prepare.py) creates an isolated
manifest with the original Rust packages as path dependencies. Its
[lockfile](oracle/Cargo.lock) keeps their dependency closure at the pin.
Every Cargo command uses `--offline --locked`. The wider workspace's
unrelated git dependencies are outside the build.

The full check verifies the four Rust files by digest. It records the
compiler commit from `K_PIN`, the SHA-256 of both executables on this
host and the output of `rustc --version`. The current run used
`378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe` and
`rustc 1.100.1 (20ddd0171 2026-11-25)`.
The pin is supplied by the environment. If present, `LASER_PIN` must
agree. No platform-specific digest override is needed. Both Lean
verifications must succeed. Approved and remaining site counts are
measurements. Behavioral checks exercise the corresponding guards.
There are no floating-point results in this crate.

Each stage has a 900-second deadline, except for the complete seed
stage (3,600 seconds). Each seed build and link has 120 seconds and
each comparison has 90. A timeout fails the run and cannot count
as a rejected mutation.

[The join script](oracle/join.sh) fixes the module order. All shared
records live in [records.lsrk](records.lsrk). The K library has no external
dependencies. [The study](research.md) describes the local text helpers,
scope, measured costs and limitations.

## Calling the library

Both functions take `s: Slice[u8]`, `origin: u32`, `grants: u32`,
then three mutually disjoint edit loans that cannot overlap the source.
For n source bytes, start with `18 * min(n, 4096) + 36` u32 words in
`t`, n bytes in `buf` and at least 28 bytes in `dst`. A token row has
six token fields and three reusable stack cells. Four extra rows support
lookahead. The initial token loan covers two tokens per byte through
4,096 bytes. Longer sources pay for additional rows as needed.
On status 3, ensure the cooked buffer has n bytes and grow the token
loan. On 4, grow the destination. The two one-shot calls restart
on retry and accept arbitrary initial scratch contents.

The adapter instead calls `ja_resume` with the same arguments, a rewrite
flag after grants and a fourth exclusive loan of 24 zeroed u32 words.
Keep these words opaque. On status 3 or 4 preserve every loan's contents
and the source and arguments, then resume with the larger loan. K saves
lexer position and stacks, the pending finding and its context, or the
current rewrite record and output cursor. It repeats only unfinished
work at the current boundary. Dropping the loans cancels the call.
Discard the continuation on success, any other status or a trap.
Never supply a fabricated or altered continuation.

The portable ABI can address 4,294,967,294 source bytes and the same
number of output bytes, including the report and rewrite together.
A u32 word count allows 477,218,584 tokens plus four lookahead rows.
These are representation limits. The adapter panics on an unrepresentable
request, exhausted capacity or a trap because the Rust API has no such
error channel. No run tested these absolute maxima.

| Returned u32 | Meaning |
|---|---|
| 1 | Origin above 1, grants above 7, or source or destination length equal to 0xffffffff. |
| 2 | Invalid UTF-8 at the input boundary. |
| 3 | Scratch too small. |
| 4 | Destination too small. Grow it and retry. |
| At least 28 | Published prefix length. A policy refusal is a complete report. |

The generated binding returns traps separately. Wasm linear
memory and native allocation limits can reduce the practical maximum.

Each control word is little-endian u32. The seven header words are
refusal count, trap count, bridge count, probe count, strict pass, pass
after rewrite and report end offset. Each finding starts with seven
words giving disposition, line, start, end, flags (inside function bit
0 and shorthand bit 1), symbol length and reason length. The two UTF-8
payloads immediately follow without padding. The second entry point
appends rewritten bytes starting at the report end when the sixth
header word is one, including an empty result for empty source.

## Evidence

The test facade in [harvest.rs](oracle/harvest.rs) imports the original
matrix unchanged. Each call records the input, arguments, full report
and any rewrite from the stock crate. It preserves each list's order
and merges lists by source position. The replay generator verifies
[the packet digest](oracle/vectors.sha256) before emitting byte comparisons
for all three arms. The check compares the recovered packets with
[committed replay tests](oracle/vectors.lsrk). It retains the earlier
[matrix checks](matrix.lsrk) as additional assertions. The test file
counts as replayed. The larger differential also checks each disposition
list independently. The Wasm run consumes the
exact bytes verified against Rust in that differential.

The [adapter](oracle/adapter/lib.rs) borrows the emitted C ABI via generated
Rust bindings, provides backing buffers and reconstructs public Rust
values. It imports only the public data declarations from the original
crate. A table generated from K's own reason literals preserves the Rust
static string lifetime without leaking strings. The adapter doubles token
storage and grows output to at least twice its old size. On a rewrite
it also allows for the source length plus the header.
The original matrix and exact-js-prelude's seeded tests link to that
adapter. There are no other tests in those two crates at the pin.

[The audit response](AUDIT-RESPONSE.md) maps each finding to its checks.
To repeat a file sweep, set `JA_CORPUS` to the printed run directory
after a successful check, then run the following from this directory.

```bash
kmutate lex.lsrk --root . --run 'bash oracle/sweep.sh' --timeout 90
```

The command builds the joined copy, runs private guard tests and compares
the committed packet digest, exact replay bytes, ABI statuses and larger
Rust-checked stream. [Equivalent edits](mutation-survivors.tsv) are
listed separately. The sweep runs outside the ordinary gate.

Scaffolding is excluded from coverage. The oracle directory outside the
adapter has 2,777 lines, including 992 generated replay lines and 306
lockfile lines. The adapter has 127 Rust implementation lines, 23 test
lines and 46 script lines. The top-level check has 42 lines. Generated
ABI files stay in build output.

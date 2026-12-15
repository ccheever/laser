# exact-js-admit in Laser K

Experimental port of Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
Shipping Rust remains the reference. One synchronous call borrows validated
UTF-8 source and exclusive scratch and destination buffers. K allocates
token slots, cooked text, parse stacks and report space within those
loans. The caller owns their backing and releases it. No state escapes
except a completed report and optional rewritten text. A short buffer or
trap discards all unpublished work. Retry from byte zero. No persistent
session, credits or cancellation protocol.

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
`RUST_TREE` pointing at the Exact3 root. The check uses Bash, Python 3.9+,
Node, Clang, rustc 1.100.1 and Cargo with the locked registry packages
cached locally. The benchmark uses macOS time for peak RSS.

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

The full check verifies the four Rust files by digest. It checks the
provisioned compiler and checker binaries against SHA-256 digests for
`dc92ac9bdf9c69cb80b57c2959c232341494323a`. This compiler emits
`git unknown`. For a different build of the same revision, provide
independently trusted `LASER_SHA256` and `LASER_LEAN_CHECK_SHA256` values
for the executables that differ. If set, `K_PIN` and `EXACT3_PIN` must
also match. The full check gates both targets on the Lean counts.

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
loan. On 4, grow the destination. Retry from the start.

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

The generated binding returns traps separately. For any failure to
publish, discard all writes. There is no progress to resume. Wasm linear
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
counts as replayed. The larger differential also checks each disposition list independently. The Wasm run consumes the
exact bytes verified against Rust in that differential.

The [adapter](oracle/adapter/lib.rs) borrows the emitted C ABI via generated
Rust bindings, provides backing buffers and reconstructs public Rust
values. It imports only the public data declarations from the original
crate. A table generated from K's own reason literals preserves the Rust
static string lifetime without leaking strings. The adapter doubles token
or output storage on demand.
The original matrix and exact-js-prelude's seeded tests link to that
adapter. There are no other tests in those two crates at the pin.

[The audit response](AUDIT-RESPONSE.md) maps each finding to its checks.
Scaffolding is excluded from coverage. The oracle directory outside the
adapter has 2,361 lines, including 835 generated replay lines and 306
lockfile lines. The adapter has 124 Rust implementation lines, 19 test
lines and 46 script lines. The top-level check has 34 lines. Generated
ABI files stay in build output.

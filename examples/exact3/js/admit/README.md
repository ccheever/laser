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

Run from the lane on macOS with its pinned compiler and Rust toolchain.
The check uses Cargo offline with the lockfile. It writes temporary
files in the lane scratch directory and regenerates [evidence.json](evidence.json).
Run the commands sequentially since they share that scratch directory.

```bash
source /Users/ccheever/k-port/lanes/js-admit/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/js/admit"
./check.sh
./check.sh bench
```

[The join script](oracle/join.sh) fixes the module order. All shared
records live in [records.lsrk](records.lsrk). The K library has no external
dependencies. [The study](research.md) describes the local text helpers,
scope, measured costs and limitations.

## Calling the library

Both functions take `s: Slice[u8]`, `origin: u32`, `grants: u32`,
then three nonoverlapping edit loans. For n source bytes, provide at least
18n + 36 u32 words in `t`, n bytes in `buf`, and 28 bytes or more in
`dst`. Two tokens per source byte cover empty template chunks. Four
additional slots cover lookahead. A slot holds six token words and
three independent stack cells, reused between lexing and analysis.
The cooked UTF-8 text fits the source size. The output size varies.

| Returned u32 | Meaning |
|---|---|
| 1 | Invalid origin, mask or length. Source limit 238,609,292 bytes. Maximum output capacity 4,294,967,294 bytes. |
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
for all three arms. The previously ported [matrix](matrix.lsrk) remains
under the transition rule in STEER.md. The larger differential also
checks each disposition list independently. The Wasm run consumes the
exact bytes verified against Rust in that differential.

The [adapter](oracle/adapter/lib.rs) borrows the emitted C ABI via generated
Rust bindings, provides backing buffers and reconstructs public Rust
values. It imports only the public data declarations from the original
crate. A table generated from K's own reason literals preserves the Rust
static string lifetime without leaking strings. The adapter treats an
unrepresentable input, exhausted output domain or unexpected trap as a
fatal integration error. The Rust interface has no capacity error channel.
The original matrix and exact-js-prelude's seeded tests link to that
adapter. There are no other tests in those two crates at the pin.

Scaffolding is excluded from coverage. The oracle directory has 913 lines
outside the adapter, including the digest and drivers. The adapter is
115 Rust lines plus 41 build and integration script lines. The top-level
check script is 11 lines. Generated ABI files are build output.

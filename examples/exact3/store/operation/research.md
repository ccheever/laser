# Store operation port

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Exact3, Interop
**Author:** Codex
**Date:** 2026-12-14

[observed] Hex slice. A separate digit pass keeps failed writes invisible.
The macOS system archive tool rejected the static library flag with
`ar: illegal option -- D` and `ar rcsD failed (exit status: 1)`.
Link the emitted C object directly. The pinned ABI includes safe Rust slice wrappers.

[inferred] Measure integrated decode and receipt generation for the rename fixture
against release Rust, alternating paired timings and a Rust repeat as noise control.
Use median paired changes and report the spread with memory. No adoption on a noisy tie.
No language change proposed for hex. Review seats remain open under the lane fence.
[observed] Initial harness link failed with `error[E0514]: found crate exact_operation compiled by an incompatible version of rustc`. Use the toolchain selected in the Exact3 checkout for the harness too.
[observed] The system linker then reported `ld: could not parse bitcode object file` (LLVM 23 producer, Apple 21 reader). Thin LTO in the matching Rust compiler resolved it. All 1,280 hex comparisons passed.
[observed] Streaming SHA uses 26 u32 words and no heap. The three FIPS cases pass including split padding. K requires explicit bindings for unit calls and u64 counts on shifts of u64.
[observed] The manifest lists build-only serde_json and sha2. K accepts the concrete ordered JSON grammar at the pin, checks all scalar layouts and tag sets and emits 32 constants. Digest 17923411978058691225 agrees. The codec is specialized to this grammar. A new layout needs a codec edit.

[observed] Decode and re-encode passed the Rust generator with all 100,000 seeds.
The first three-arm replay passed 29 entries. Validation precedes publication of the
offset count. The checked copy and borrowed form share the checker, so the Rust
refusal comparison is important. The generated replay is a sample, while the
native differential traverses the full loops. No language change needed for wire reads.

[observed] The full native evaluation differential includes the Rust tree oracle,
lazy retries and 2,048 UTF-8 cases. K uses a snapshot table rather than a stored
callback. This makes row lifetimes explicit and adds validation and lookup work.
Repeated proposals preserve first mention order. The 31-entry three-arm replay
also checks seeded faults and excessive work. K requires a separate edit marker
on each writable argument. Grouping two yielded `[LSR1003] cannot .set(...) on read-only in Slice`.

[observed] After the coordinator merge the compiler pin stayed at af0e038d.
There was no numbered base snapshot. The adapter and vector checks use the
local UTF-8 and receipt codecs. The initial catalog helper combined execution
and output loops and failed Lean cutpoint 56. Splitting the loops into
op_matches kept all assertions. A first oracle edit inverted the nonce and
evaluation parameters on probe (E0308, expected Option<u64>). Correcting the
argument order passed the Rust tests.

[observed] The callback ABI issues explicit requests and consumes completed
answers. Each new call recomputes a prefix using the saved answers, including
receipt hashing. Each snapshot operation is issued once. Rust retains its
public value types and loans. The initial overlay compile reported
`error[E0432]: unresolved import Instruction` from work.rs. Restoring the
type import under cfg(test) was enough. No changes to the tests.

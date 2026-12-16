# Second independent audit of members

The reviewer refuted the rung 3 evidence at 549c1a092f. The K answers
matched Rust. I put all nine files back at partial rung 2 while fixing
the test. The [first response](AUDIT-RESPONSE-1.md) records the previous
run. Its dispatch test established only that the calls occurred.

## F1 · Does the adapter use the result?

The normal run still compares output bytes and layout counts against
the unmodified release Rust crate. It records successful K calls in a
test copy of the bindings. The Rust control records none. This includes
all 22 runtime entries, with distinct keys for the two failure families,
47 step tags and 91 row layouts. Constants come directly from K data.

The [driver](oracle/vectors.rs) repeats a public call with the same
inputs. [Instrumentation](oracle/routes.py) changes a result only after
the named native call succeeds. The [probe](oracle/challenge.rs) requires
exactly one such call during that repetition. An unchanged public answer
fails the test. Probe calls cannot contribute to the normal trace.
The final comparison requires a positive probe count for each route.

* Strings receive alternate bytes. Static words receive another member
  of their vocabulary. Booleans flip. Lookups switch between an existing
  index and absence. Empty tables have only one legal answer and remain
  ordinary parity cases. Populated tables exercise both hits and misses.
* The [editor cases](oracle/edits.rs) observe the returned marks and
  the retained attribute count separately. They also observe a changed
  callable bit, a cut and a swap within one state list. Each run starts
  with an independent copy for destructive edits.
* A scalar cell changes the reconstructed Rust payload. Where every
  field is a borrowed handle, substitution must trip the matching handle
  assertion. A unit variant has no cells, so its row tag is corrupted
  and the row check must fail. The driver checks the panic reason.
  These last two cases test validation, the only operation on those
  identities. Rust retains the source objects.
* The parameter string buffer now has room for one byte even for empty
  input, so the check can substitute a nonempty result. The ordinary
  return length still comes from K.

I seeded the reviewer's three faults individually in a disposable
adapter. Each called K, saved its result and returned the original Rust
body. I used wrapping_add for the release behavior of argument in the
debug test build. With probes off, all three answer files matched the
release reference byte for byte. With probes on, the driver failed
each time and identified the ignored result.

~~~text
adapter ignored K result: cs_argument
adapter ignored K result: cs_param_attr
adapter ignored K result: cs_param_text
~~~

I then repeated the fault for [all 23 public bodies](oracle/round2-fallbacks.tsv)
one by one, including both failure families. For destructive edits I
gave K a copy and applied the Rust implementation to the original.
I collected both declaration iterators into vectors. Every fault
matched the ordinary answers and failed its result probe.

As a separate control I kept the successful call count but suppressed
the result change for one key at a time in the scratch binding.
All 160 runs exited unsuccessfully and named the selected key.
The tests cover the exercised inputs and outputs. They do not prove
the behavior of every possible conditional fallback.

## F2 · Reproducing the build

The old label assertion failed locally. The lead's SNAPSHOT file said
006 while fields, number, radix and text already matched 007 byte for
byte. [The base check](oracle/base.py) reports the label difference and
checks each file against the newest published snapshot. Substitution of
text.lsrk from 003 in scratch failed with
`text.lsrk differs from base snapshot 007`. No lead-owned file changed.

## G1 · Limits

The coverage notes now give the shared u32 loan and index domain.
A text result has at most 2^32−2 bytes because CS_NONE occupies the
last value. The checked adapter can panic on an oversized actual loan
or projection. No 4 GiB fixture was allocated. A diagnostic ordinal
is a u64, independent of these limits. The release Rust comparison
includes the wrap to zero for a free function at u64::MAX.

## G2 · A second test per thin boundary

The [new cases](tests.lsrk) exercise a different free function at
u64::MAX with exactly 19 output bytes and a component with one inject
and no other declarations. The 32 standalone tests passed. In scratch,
changing +%1 to checked addition failed test_cs_mem_idiom_wrap with an
overflow. Changing group<2 to group<1 failed test_cs_mem_names_inject.
Each mutant passed the remaining 31 standalone tests.

The compiler upgrade leaves the K implementation and archived vectors
unchanged. The focused cases changed for idioms and members. For the
other five files, [the sweep record](oracle/sweep.json) preserves
the original compiler pin, an SHA-256 of the module and its transitive
focused cases, and a digest of the sampled results. A mismatch triggers
a fresh sweep. The standard seed is 41 with at most 12 edits per file.
See [evidence](evidence.json) for the pins and counts.

## Rerun

The clean archive of f26ca21f6c retained all 789 file hashes. The
release and adapted drivers agreed on 1,941 answer rows. The adapted
driver passed 1,023 result probes covering all 160 routes, the 167
syntax tests and one contract-validate test. Both bad-cut checks
observed their expected panics. All 587 replay cases passed on native,
ASan/UBSan, Pilot and Wasm. All 74 negative cases passed. The direct
comparison matched a million inputs per text operation, with 128
additional invalid bytes rejected. Both refreshed sweeps rejected
12 of 12 mutations each. The other five retain 60 prior refusals.
The nine files are back at rung 3 for the shared document domain.
Independent confirmation remains with the coordinator.

## Host

The reviewer needed a clang workaround on a different SDK. This run
used the toolchain in the lane environment on macOS arm64. The scripts
make no linker substitution. Linux x86-64 remains unverified.

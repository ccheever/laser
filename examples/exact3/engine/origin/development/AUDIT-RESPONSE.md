# Independent audit response

The audit confirmed both rung 2 rows and found no differing answer in the
unmodified implementation. The following changes address gaps in what the
checks could prove. The session failure remains visible in the exit status.

## F1. A Rust result could replace a K result

The linked oracle compares the ordered [call transcript](oracle/calls.tsv)
as well as the [Rust output](oracle/vectors.tsv). The generated wrappers
record each successful return, including the arguments, output words or
text, and the lengths and result for each comparison. Counts of distinct
functions remain useful for the unmodified suites, where order varies.

A matching transcript alone cannot detect a discarded answer. In a second
build [the control driver](oracle/bypass.py) links mutated K functions into
the same adapter. Each fault must change a Rust result or produce an actual
runtime panic. A compiler or linker failure fails the check. With the right
answers restored, substituting the correct Rust answer at each public entry
and at audit sites a1 and a3 through a8 must still match Rust but change the
transcript. The a7 control constructs the links with Rust. For a2, discarding
K's answer and comparing in Rust leaves the transcript unchanged. The check
detects that bypass because the always-equal K fault then loses its effect.
The driver restores the original library and bindings and rechecks the rows.

## F2. Mapped paging and viewport bits

[The adapter](oracle/adapter/lib.rs) installs paging before or after the
mapped decoder according to bit 64. Origin captures that decoder when
paging is installed. The mapped paged Products contract in the Rust oracle
requires mask 81. L5 drops paging and L6 drops its decoder bit. Both must
affect the linked oracle.

The stock viewport row contains Rust's three default bit patterns.
[Instrumentation](oracle/integrate.py) checks the actual Viewport argument
at the call to Collecting::opened_selected against that row. The field in
Collecting is private and separate from CoreEngine's viewport sample.
The linked tests substitute another dimension for each word, including L7.

## F3. Selection ownership

K requests admission, chooses the callback mask and calls eo_select on
the admitted facts and mask. Its answer drives the next request. Origin
decodes the envelope and must validate and construct the opaque Rust
SelectedCollection or supply its error. The adapter checks agreement.
Selected opens use their existing selection. [Coverage](coverage.csv)
assigns no dependency implementation to this crate. A linked fault forces
a false selection and [K tests](oracle/origin.lsrk) cover all 16,384 wire
pairs against a field-by-field transcription of the callback requirements.
These include synthetic combinations that cannot be built in Rust.

## F4. Vendor mutations

The discovery step follows [the join](order) and uses the K in each copy
with committed vectors. It tests the entire origin links and opening files,
including clock conversions, builders, reader precedence, envelope prefixes,
list binding, header folding and Web selection. It also runs on the exact
viewport function imported from API. Its float literals need hand edits.
The two types files contain no functions. Timeouts, missing results and
unexpected survivors fail the run. [The ledger](mutation-survivors.tsv)
explains the equivalent edits.

## F5. Unknown text tags

I reproduced m06 passing the old replay. The new test failed on m06 on
all three arms. It requires zero and an untouched 64-byte destination for
unknown requests through 40, including 22, and u32::MAX. Valid tags have
short, exact and longer loans. The [hand edits](oracle/mutations.tsv)
include m06. The audit's m12 is equivalent because request 10 returns
in the earlier test-map branch. The native sweep exercises m18 with
differences beyond the first 65,536 bytes.

## F6. Session totals vary by host

The driver keeps the caller's temporary directory for socket paths and
accepts EOD_SESSION_TMP to override it. It honors CHROME and looks for
installed Chrome, Chromium or a Playwright headless shell. It measures
all suite totals and compares test names and outcomes on the same host.
The auditor saw 214 passes, 229 failures and 76 ignored with both builds.
The [run instructions](README.md) document the Linux isolation used here.
A failing dependent still blocks rung 3.

## F7. Compiler checks

The length guard protects the dynamic eq_at needle. The same-length edit
and always-equal fault exercise content comparison. The seeded native
sweep checks direct and windowed results against Rust, including empty
and multi-window inputs. Both target builds check the joined names.
The viewport literals go directly to f32_to_bits. This join has no arena,
platform math, signed 64-bit slice or large Wasm local.

## F8. Snapshot drift

I refreshed origin/lib.lsrk, origin/links.lsrk and api/viewport.lsrk.
All eleven vendor files compared byte for byte with their sources at
49a000de2. The build selects the unchanged default viewport function to
avoid importing unrelated API message codecs. No base snapshot is vendored.

## Verification result

On compiler 9d7587d8, the [clean run](evidence.json) passed 65 tests on
each of four execution paths, matched all 62 Rust rows and recorded 164
native returns. The checks detected all 13 linked K faults and all 13
adapter bypasses. All 31 hand mutations and 445 of 449 generated mutations
were rejected. The four remaining changes are equivalent. All five crate
tests passed. The unmodified session suite failed the same 11 tests in
both runs, with 432 passes and 73 ignored in each. The full check reports
failure and both coverage rows remain at rung 2.

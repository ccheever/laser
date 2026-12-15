# Independent audit response

The audit of Exact3 fa6a2bcc confirmed all ten MCP rows at rung 3.
[Coverage](coverage.csv) retains the six source and four test rows and
names the new K transport and the remaining host interfaces. No partial
or untouched MCP files remain. The checks below run through
[check.sh](check.sh). The [README](README.md) lists the environment and
the separate mutation sweep.

## F1. Publication at the call cap

The session path refuses an over-budget call before publication. The
new direct test `test_mcp_publish_cap` in [replay.lsrk](oracle/replay.lsrk)
starts at zero with a limit of one and tag 34. It checks the first charge,
the second call at the cap, a lowered cap and equality at u64::MAX.
Removing the comparison as in M10 made this test return false on Native,
ASan/UBSan and Pilot. The gate now seeds that edit in
[mutants.tsv](oracle/mutants.tsv) and requires those three failures.

## F2. Commit counters at u64::MAX

Before changing K, I set word 5 to u64::MAX and published a committed
tag 34 with one row, one field and no audit entries. All three arms
trapped. Pilot reported an integer overflow at 18446744073709551616.
The focused run passed six of seven tests. With M10 it passed five.

[session.lsrk](session.lsrk) now checks the available range before
adding to commits, changed rows or changed fields. They saturate as in
the Rust invoke path. The epoch already saturated. Audit sequence
overflow still refuses before modifying state. The focused run then
passed seven of seven. `test_mcp_publish_saturation` covers exact fits,
ordinary increments and overflow of all three counters. A second
negative control changes the saturation result.

## F3. Generated differential

[generated.rs](oracle/generated.rs) drives the same [host and session
calls](oracle/model.rs) on the pinned library and the K overlay. The
seed is `0xd69e249a3af570b1`. The gate requires at least one million
comparisons in **each** family and records each observed count.

* JSON-RPC includes generated values, duplicate keys, notifications,
  escaping, invalid surrogates, number classes, nesting and frame limits.
* Stdio covers all byte values, invalid UTF-8, LF, CRLF and missing
  terminators. Both frame families run on ordinary and development sessions.
* CLI compares exit code, stdout and stderr separately. The harness
  supplies argv and empty stdin and captures writes in process for both
  CLI bodies. It uses a scratch fixture for valid projections. Real
  process tests separately cover the original binaries.
* Context compares acceptance, error variants and public text with and
  without declared routes. Inputs include dot segments, controls,
  parameterized routes, UTF-8, selection counts and byte limits.
* Pagination sends the cursor through tools/call, including non-string
  values, controls, absent registrations and byte lengths around 1024.

The first mismatch or panic reports the seed, family, index and input.
The generator links the same operation dependency on both sides for
the host types. These inputs never evaluate an operation. The Cargo
integration run links the vendored K operation implementation.

## F4. Adapter bypass and JSON ownership

[run.py](oracle/run.py) first runs the intact overlay, then edits only
generated scratch files. It makes the shared frame entry return None
and requires both the MCP and development suites to fail. Separately it
makes the CLI return success without doing any work and requires the
evaluation suite to fail. Both runs must exit 101 with named failures
from the passing run. Compile errors and an empty selection fail the
gate. A finally block restores the original source in each case.

K base_pull and base_unquote decode error strings, audit rows, schema
and effect messages. [transport.lsrk](transport.lsrk) writes typed host
values with K quoting and numeric formatting. The [adapter](oracle/adapter/codec.rs)
supplies typed events and materializes borrowed Rust views. It still uses
serde_json::Value and json! as typed containers. The public Serialize
derives remain for Rust callers. The generated differential compiles
the overlay without them. No adapter Deserialize or serde_json text
parser is needed. Contract compilation, projection, policy and I/O
remain host effects. The conversion of host events has direct tests
for escaping, numeric types, invalid lengths and short output loans.

## Follow-up mutation sweep

The new [trial log](oracle/mutations.tsv) covers all 13 top-level
implementation files. Of 482 edits, 467 were rejected on the first
pass and none timed out. The added tests rejected eight more. They
cover a short audit plan, queue bounds, empty and odd event slices,
separators at capacity, scalar writes and the JSON spelling of 1.0.
[Recheck](oracle/recheck.py) also rejected every occurrence of the
operator on the history guard. It skips seven [equivalent edits](mutation-survivors.tsv)
in this sample. The explanations also retain earlier equivalent edits.
This is a sample of the available mutations.

## Verified results

The [clean run](evidence.json) on compiler 2f0700f0 passed 976 tests
on all three native test arms and Wasm, refused all 38 seeded faults,
and matched a million inputs in each of five families. The intact
overlay passed the 19 original MCP tests, two supplementary tests,
one overflow test and both consumer tests. The frame bypass failed
four MCP and six development tests. The CLI bypass failed the evaluation
test. Both exited 101. The restored executable matched all 21 process
cases again. See [research](research.md) for the archive and host limits.

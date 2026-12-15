# Publish integration boundaries

These counts use physical lines at the Exact3 pin. They identify the
smallest affected Rust region, including comments within a function.
They do not estimate equivalent K lines. Integration credit applies to
whole files. No new compiler defect is alleged.

| Rust path below contract/cli | Capability needed | Directly affected region | Probe |
| --- | --- | --- | --- |
| src/publication.rs | A typed journal reader that preserves serde's exact diagnostic and stream position | read_journal, lines 271–312, 42/573 (7.3%). The derive at 174–185 still supplies diagnostics. | [publication](repro/publication.lsrk) |
| src/reach.rs | The declared-manifest callback chain over the original compiler context | Auth and native hatch requests at 34–41 and 54–60, 15/245 (6.1%). The caller cannot finish a declared manifest without them. | [reach](repro/reach.lsrk) |
| src/surface.rs | A green unmodified Contract integration run | No remaining analysis function lacks K code, 0/182. All 182 lines are below rung 3. | [surface](repro/surface.lsrk) |
| tests/it/launch_identity.rs | A K driver that produces lowering warnings through cli_compile_warned | Both tests, 146/146 (100%) | [launch](repro/launch_identity.lsrk) |
| tests/it/plan_surface.rs | A K compiler driver with terminal and GUI entry points | Both tests, 104/104 (100%) | [terminal](repro/plan_surface.lsrk) |

The reader accepts named and positional records, skips unknown fields
and refuses duplicate or missing fields. Its -2 response loses the
field name and position. On this path only, Rust invokes the reference
Deserialize implementation for Vec of Artifact to obtain its error.
A successful Rust decode after K refusal is itself an error. The host
also retains the directory and lock operations, slot traversal and OS
error construction. Whole-buffer reads can differ from a buffered reader
if the file fails late. The journal probe shows two distinct missing
fields with the same K status.

The manifest cursor requests auth before identity and hatches before
navigation. The host still supplies check_build and hatch_rows, searches
the native tool rows, projects manifest values, applies updates and
constructs top-level CompileError values. The separate K agent join
supplies the tool signature and digest. The native, manifest, driver,
analysis and command directories have only inventories. The two
compiler test files need the producer chain through lowering, encoding,
both decoders, generators and command dispatch. Captures alone give
neither file replay credit.

## Reproducing the boundaries

From the publish group, append the two host probes to the same staged
source used by the check. On Darwin use the system linker as in check.py.

```sh
python3 oracle/join.py > "$TMPDIR/boundary.lsrk"
cat repro/publication.lsrk repro/surface.lsrk >> "$TMPDIR/boundary.lsrk"
if [ "$(uname)" = Darwin ]; then export CCC_OVERRIDE_OPTIONS=x-fuse-ld=lld; fi
"$LASER" test "$TMPDIR/boundary.lsrk"
```

Both probes passed on all three native arms. The surface probe reaches
the filesystem request. It does not reproduce a Rust stack overflow.
The actual integration reproducer is ./check.sh and its unmodified
stock_suite and adapter_suite commands. The full suite remains a
separate gate even when all assigned cases pass.

The other three probes use names from the lead's interface. Search the
CLI group sources for a declaration first. No declaration was present
for these three names. Running laser check on each corresponding probe
reported LSR0102, unknown K function cli_hatch_rows, cli_compile_warned
or cli_compile_terminal respectively. The probes exercise linkage only.
The producer signatures cannot be verified until the owning groups
provide them. No stubs are linked into the publisher.

## Friction

* Joining space-indented base digest with tab-indented modules raised
  a mixed-indentation diagnostic. Normalize indentation in scratch and
  include each declaration once. Module-level imports of private helpers
  would avoid this staging step.
* A mutable byte view raised LSR1013 and a take directly on a byte literal
  raised LSR0107. Use an immutable local followed by a prefix of variable
  length. A conditional loan expression would make the trace simpler.
* The journal decoder initially used ordinal*=2 and declared two editable
  buffers in one group. K rejected the assignment and treated the second
  buffer as read-only. Use ordinal=ordinal*2 and repeat edit for each loan.
* A flipped loop condition can run indefinitely. A CPU bound applies to
  each mutant after an unchanged baseline. Stock and adapter test logs
  include expected panics with an extra annotation. Parse that annotation
  and resume previously unreported names after a process abort.
* The Darwin LLD override failed on SDK stubs and unresolved printf in a
  standalone probe. The system linker succeeded, as in the main harness.
* The lead inventory counts newline separators plus one, producing
  1,255 inventory lines for 1,250 physical lines.

## Full-suite failure on the pinned toolchain

Stock Rust and the adapter each passed 2,275 Contract tests, failed 116
and ignored two. Both aborted in stack_depth::deep_whens_fit_a_small_stack
and passed 19 dependent tests. The failing targets were compile_cost,
it, llp1248_wave1, pages, ported and vnext. For notes, the instruction
ceiling was 33,762,858. The observed minimum was 34,001,268 on stock
and 34,070,091 on the adapter. The independent failure-name comparison
was empty. The integration failure remains a blocker on all source rows.

## Compiler source sync

The installed compiler and checker advanced to 91ed8193 during this work.
The final check and benchmark ran with that pin from lane-env.sh.
The latest fetched port/exact3 branch at 0b618a2e6 still has older
compiler sources. A comparison of crates/ with 91ed8193 reports 43
different files. The lane has merged port/exact3 and has not edited
the compiler or merged compiler-next. The coordinator must land the
compiler update on the integration branch before a checkout comparison
can pass.

# Bidi group

One large-table limit remains on this pin. See NOTES.md for the lead request. Four optional full Unicode tests remain
unrun because EXACT_UCD_DIR was unavailable. The checked-in fixtures ran.

## Friction

The paragraph resolver in src/bidi.rs uses the current run count to
schedule another phase. Passing it from the edited job in the same
call failed. A minimal example for laser verify alias-check.lsrk
--target=native64 --lean follows.

```text
record TeExample:
	count: u32

fn save(edit j: TeExample, chunks: u32) -> bool:
	j.count=chunks
	return true

fn copy_count(edit j: TeExample) -> bool:
	return save(edit j:, chunks: j.count)
```

```text
[LSR1003] Error line 9:2 (153..190): aliasing conflict on `j`: cannot acquire Shared access while Exclusive lock (from 168..204) is active (Law 1)
hint: Separate the conflicting accesses. If a call needs a scalar from the value it edits, read that scalar into a local before the call.
```

I wanted the scalar read evaluated before the edit loan starts. I used
a local before te_bidi_next instead. This keeps the transition in K.

The generated owner binding for a text slice such as
`fn poll(text: Slice[u8]) -> i32` emits the following guard.

```rust
if arg_text.len() > i32::MAX as usize { return Err(Error::Bounds); }
```

Direction, level compaction, direct CSS and projected UTF-8 now cross
the adapter in parts. The 4 GiB compact ASCII probe lends the same
1 MiB page 4,096 times. Mixed-direction input still allocates a cell
per scalar, even if every individual page is small.

### Global arena indexing

Rust's resolver builds `Vec<C>`, level runs and isolate mates indexed
by usize. Its visual planner holds `Vec<usize>`. The emitted native
`laser_arena_push_slow` returns NULL when a->len reaches INT32_MAX.
This also bounds segmentation word tables and the projected Flow tables.
To retain K ownership of arbitrary-size tables I need indexable pages
in a K owner and wider shared row IDs. Running
`laser build wide.lsrk --owner Direction --lean --release --emit-abi wide`
on this file

```text
owner Direction:
    pages: Arena[Arena[u32]]=arena_new(0)

    fn count() -> u32:
        return pages.len
```

produced

```text
native K build: LSR0102 Arena requires a record, scalar or handle element type
LSR0102 Arena requires a record, scalar or handle element type
LSR0102 Arena requires a record, scalar or handle element type
LSR0105 arena_new needs an Arena[T] destination
LSR1005 allocator requires a matching Arena or Pool type
```

K streams compact and pure LTR paragraphs, retains cross-page bracket
history and streams direct CSS with two independent loans. Mixed runs
and visual reordering need random access. A single mixed paragraph or
visual line over 2,147,483,647 cells still exceeds the owner's storage.
Splitting such a paragraph into independent bidi resolutions would change
the answer. No Rust implementation handles it behind the adapter.

The private streaming helper initially used `out` as a parameter name
and got LSR0002, expected parameter name. A CSS method
parameter named size hid owner state and got
`native K build: K line 3808: duplicate method or parameter hides owner state`.
The parameters are now result and total.

## Corrected harness failures

* `AssertionError [ERR_ASSERTION]: laser_test_te_seq_0` with
  `undefined !== 1` came from a detached Wasm view after memory growth.
  The group runner now reacquires the view after each test.
* `error[E0463]: can't find crate for te_direction` stopped Cargo with
  exit 101. The scratch build script adds the direct crate search path.
* `error[E0428]: the name FIRST is defined multiple times` came from
  applying instrumentation again to the same ABI. Rebuilding clean
  bindings before instrumentation resolved it.
* `KeyError: 'tests'` followed passing Rust suites. The driver now wraps
  suite results and the runtime audit in the same structure as the lead.
* The initial mutation campaigns reported survivors for the removed
  character level, short break reads, repeated visual initialization,
  projection finalization, exact offset lookup and early restore.
  The added cases in the visual recorder, replay and native probes
  refused all six on rerun. See research.md and mutation-sample.tsv.

## Audit follow-up

The parent inventory check raises `AssertionError` on
`text/engine/src/bidi.rs`. Its split-on-newline convention yields
1015, 172 and 698. The audit requests wc -l, which yields 1014, 171 and
697. The group records the physical counts. The parent checker belongs
to the lead. NOTES.md specifies the one expression to change and the
need to reconcile sibling rows. The nine-group build and native suites
were run separately from this ledger assertion.

A first CSS projection method used a parameter named dst, also the
owner's break arena. The compiler reported
`native K build: K line 3523: duplicate method or parameter hides owner state`.
The desired loans export projected bytes and segment offsets. Their
parameters are now called bytes and offsets. The first negative-control
build failed with E0463 because it found the ordinary owner crates.
It now searches its own generated crate directory. Four sampled defects
survived the initial new probes. The missing loan, out-of-phase word,
out-of-phase poll and non-exact projection cases now reject all four.

Before rebasing the visual range, generated::te_limits failed at
`assertion failed: job.line_begin` for three cells straddling 2^32.
The stock compact paragraph returned a line. Both now return its levels
and absolute order. No large allocation is needed to exercise this case.

The first parent build after introducing the CSS stream failed with
`[LSR0102] unknown K function te_css_has`. The small adapter build loads
only join.txt. Its CSS stream depended on the private word search.
Moving the stream to native.txt kept the group programs byte-identical
and fixed the parent build. Both the joined verification and staged
engine, balance and typeset runs passed on the next attempt.

Both standalone builds passed. A supplementary cmp reported
`te_direction.lsrk differ: char 740358, line 3713`. The standalone
generator appended one extra newline before each owner. It now adds
the final newline only to the portable file. All three comparisons pass.

The repository gate printed `LLP references and metadata: spawnSync
python3 ETIMEDOUT` and `Gate exceeded its 60-second budget.`
The compiler notes prescribe running each part separately on this
shared machine. All four commands succeeded separately. Budget tests
passed 22 of 22. Issue format passed and ref-check reported 337
documents and 2,475 references with zero errors and zero unchecked.

# Replace an imported edit without rebuilding its consumer

[LLP 0049.017.009.000](../../../../llp/0049.017.009.000-call-contracts.rfc.md#assessment)
asks how to separate the proof a caller needs from an author's choice
of implementation.

[The observer](app.lsrk) needs a committed count and the destination
*after* the edit. [A](provider.lsrk) splits the task at a supplied cut.
[B](single.lsrk) checks the same cut and processes the entire input
once. Both turn the worker's pending count into a committed count.
On `[7,0,8,9]` the worker over the whole view returns 3, the provider
returns 1 and the observer returns 7. A reader of the old heap can
silently get a different value even with the correct count.

## Reproduce

Run [the earlier check](../README.md#replay-on-apple-silicon) first
on Apple silicon. Keep its environment, `work` and current directory
(`examples/crossing/resume`). Use absolute paths.

```sh
"$LASER" query region modules/app.lsrk one.lsrm --value-input \
    --caller worker.checked --project-clients provider.split,app.last
python3 -B modules/check.py "$work/bind" "$work/results"
```

The last client names the entry module. List dependencies first.
Call sites are numbered in traversal order **within a client**,
including both worker and other imports. For each site, one of
`_hooks i` or `_imports i` supplies its action. Names are UTF-8 bytes.
`ids` carries the source function ID, lowered span start and end,
and target function ID. IDs are local to a module. They help locate
a regenerated call, and can change after a private edit.

The driver resolves one provider to export the open client. It then
compiles [Consumer](Consumer.lean) in isolation with the generated
quotation, before building any provider proof. Each binding checks the open and closed
commands and site data. The test changes the hook on one open call
while leaving the closed code untouched. [Copy](Copy.lean) asks for
a particular semantics. The generated `Pin.lean` asks for particular
words. Both are additional requirements. Only the flattened control
runs `test-region`. The ordinary imported builds below use portable K.

## Native comparison

Set `BEFORE` to the absolute path of a compiler without the new query
(e.g. built at `317e5d227`). Use Rust 1.99.1 via rustup, LLVM
`llvm-objdump`, Apple Clang and a checkout of Ibex3 with the release
`ibex3c` already built. See the [recorded revision](../../../../llp/0049.017.009-composition-across-modules.research.md#baseline-before-the-swap).
Use the default Cargo target directory for the scratch Rust program.

```sh
unset CARGO_TARGET_DIR RUSTC RUSTDOC
python3 -B modules/measure.py copy "$work/copy" "$work/results" "$BEFORE"
python3 -B modules/measure.py variations "$work/copy"
python3 -B modules/measure.py ibex "$work/pc" "$IBEX"
```

Only the scratch copy of the decoder makes `Boundary` public.
[The independent author's code](observe.lsrk) is copied there.
No production file changes. The driver compares complete scratch
and a canary, including cases where an invalid instruction or an
incomplete instruction wins over exhausted output capacity.

[Samples](data/) are group, paired round, path and nanoseconds per
call (copy) or batch (PCs). `ia` and `ib` are imported A and B.
`la` and `lb` are local, `ra` and `rb` their Rust counterparts.
`ia2` and `k2` repeat the same function as noise controls.
`tuned` fuses copy and observation or uses a byte-width table.
`full` means full traversal for copy and full capacity for PCs.

`copy.csv` and `pc.csv` are the main runs. `earlier.csv` and
`firstpc.csv` retain earlier runs to show between-run variation.
`inline.csv` permits Rust to inline. `lto.csv` recompiles the
imported modules' emitted C with Clang link-time optimization.
`both.csv` varies both together. Each output directory retains
`linked.s`, `samples.csv`, `run.log` and `results.txt`. To recompute
paired intervals, put one CSV in a fresh directory as `samples.csv`
and run `python3 -B modules/measure.py summarize DIRECTORY`.
The cache, scratch files and machine instructions are local to a
run. None of these experiments changes ordinary build selection.

## Reuse and retry

[LLP 0049.017.010](../../../../llp/0049.017.010-composing-verified-programs.research.md#assessment)
extends the same commands above. Use a fresh work directory.
`check.py` compiles [the conditional law](Publish.lean) separately
and checks its axiom reports. The edits include a second import to
an identical provider. Distinct abstract returns expose an accidental
change to the second ordinal even if both providers return equal data.

`measure.py ibex` regenerates the two Ibex3 apps, checks the table
against Rust, reproduces the typed export refusal and tests
[retries](retry.lsrk) on the same storage. It compares the guarded
observation and [direct variants](bounded.lsrk). These variants
preserve the sentinel and scratch contract only. `guard2` repeats
`guard`, `direct` uses the full table and `table` uses the extracted
widths. `bounded` limits stores by both lengths. `advancing` also
uses a guarded modular addition. Rust `flat` and `tuned` observe
a record. `word` and `byte` return the value directly. `limited`
uses the same length bound as K. `abi` and `limit_abi` call the
byte and bounded Rust bodies across a separate object boundary.
Keep the rustup proxies on PATH ahead of an installed toolchain
so the explicit `+1.99.1` arguments select the intended tools.

[Final samples](data/retry-pc.csv) include the independent poisoned
case in setup. [The preceding run](data/retained-pc.csv) has the same
timed arms. The `*-pc.csv` files starting with `direct`, `width`,
`bounded`, `repeat`, `limited`, `subtract`, `advance` and `finish`
are successive development controls. Only `finish` and later use
separate Rust object code for ABI timing. Earlier constant statuses
could disappear. The summarizer also recognizes the removed
subtraction and early-return arms. See [costs and limits](../../../../llp/0049.017.010.001-published-storage.rfc.md#paired-results)
before comparing any columns.

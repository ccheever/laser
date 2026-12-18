# Whole procedure inspection on Darwin Arm64

[LLP 0049.019.003](../../../../llp/0049.019.003-whole-procedures.rfc.md)
describes the experiment. Use the pinned Lean toolchain and
LLVM 22 llvm-mc.

```sh
laser query entry program.lsrk f.lsrm --json
laser query entry program.lsrk f.lsrm --symbol-prefix gold_ --require-linked-entries IMAGE --json
laser query entry program.lsrk f.lsrm --proof-input
```

Keep a portable K specification with a public `@export_abi`,
`facets no_gc` and `certify no_alloc`. Use u32 or u64 and
`Slice[u32]` inputs, optionally `edit`, with a u32 or u64 result.
Arguments and the final result pointer fill x0 through x7.
A view uses one pointer and one length register. This requires
the Darwin ABI. Example of the companion file for a function
returning its only u32 parameter

```
machine arm64 f abi align 32:
	clobber x0
	entry:
		str w0, [x1]
		mov w0, #0
		ret
```

Declare all clobbers using x0 through x17, v0 through v7,
v16 through v31 and `nzcv` for flags. W writes kill the
corresponding X register. Use named destinations, one
instruction per line, `//` comments and labels ending in `:`.
Integer immediates take decimal or hex literals. Spell a label
displacement in bytes, e.g. `adr x10, found-448`. Supply every
possible destination of a computed jump, comma-separated after
the register, e.g. `br x10, first, second, found`. Address
formation supports a local ADR plus a shifted zero-extended
32-bit leading-zero count. `align 32` inserts enough NOP words
to reach the next 32-byte boundary if necessary. No assembler
directives, macros, constant expressions or literal encodings.

The JSON rows use zero-based word positions. `--proof-input`
prints the Lean dispatch calculation for an entry with an indirect
jump. Register flow, operand encoding and the inferred input
range remain trusted. This query checks a supplied linked
interval when requested. It never selects an implementation
for a build. Memory bounds, termination and equivalence remain
open. Keep the production implementation unchanged.

## Reproduce the measurements

Use the same Darwin Arm64 tools as the [original line experiment](../README.md).
The harness uses a fresh directory. It first checks the requested
words against the original independently assembled pair and the
Rust assembly control. Only identical words can reach the client.
It compares the two resulting linked entries through the compiler,
checks the same words at live addresses, runs the original logical
oracle for all six implementations, then times the pairs. The
additional count and overflow tests run against the K words.
The refusal run checks changed copies offline. It never runs them.

```sh
cargo build --offline -p laser-cli
q=examples/crossing/line/whole
d=$(mktemp -d)
laser=target/debug/laser
python3 -B "$q/replay.py" "$laser" "$d/run"
python3 -B "$q/replay.py" "$laser" "$d/run" --refusals
lean -DwarningAsError=true "$q/Prefix.lean"
"$laser" query entry "$q/../coral/line.lsrk" "$q/hit.lsrm" \
  --symbol-prefix whole_ --require-linked-entries "$d/run/last1" \
  --proof-input > "$d/dispatch.lean"
lean -DwarningAsError=true "$d/dispatch.lean"
cargo test --offline -p laser-cli --test outcomes entry:: -- --nocapture
```

Set `LASER_LEAN_CHECK` to the absolute path of the built checker.
Run the ten tests with the repository checker available and
check for skip notices. The tests include the four earlier proof
entry cases and six whole procedure cases. They require successful
linked demand and rejection of unsupported build selection.

```sh
cd examples/crossing/line/whole
python3 -B replay.py
python3 -B -c 'from replay import Path,report; report(Path("repeat.csv.gz"))'
```

`paired.csv.gz` uses the disclosed frozen kit. `repeat.csv.gz`
comes from a fresh build after the review changes. Both use the
same seeds and have the same `linked.json`. The printed columns
give length, workload, comparator, median ratio of K time to that
comparator, a paired session bootstrap interval and four individual
layout medians. In `replays.txt` each row gives the repetition,
layout, elapsed seconds, dispatch proof digest and image digest.

The [author record](author/NOTES.md) uses a separate scratch
directory with the inputs listed in [freeze](author/freeze).
The supplied image was `first0` of the [earlier run](../mainrun/build.json).
Its exact offsets are local to that run. The frozen binary and
image are omitted. The independent expansion helper is retained
to show how the supplied listing became the two K files. The
current compiler reads those files directly. Neither the helper
nor the independent assembly file participates in the query.

The [seven proof changes](dispatch-refusals.txt) apply to the
generated `dispatch.lean` from the command above. Word and bit
indices start at zero in `def words`. For the final three rows
substitute the indicated values only in `def jump17`. Replay a
fresh copy for each change. All should fail at `checked17`.

## Exercise the existing K caller

From the repository root after the fresh measurement build, with
the same `laser` and `d` as above, run

```sh
laser="$PWD/$laser"
q="$PWD/examples/crossing/line/whole"
cp -R "$q/../coral" "$d/portable"
cd "$d/portable"
"$laser" build client.lsrk --release --portable-blocks \
  --require-object-leaf line.fit,line.hit --symbol-prefix gold_ \
  --emit-abi out --static-lib out/libline.a --json >portable.json
clang -std=c11 -O2 -Iout tests.c out/libline.a -o testk
./testk
clang -std=c11 -O2 -Iout -Dgold_fit=whole_fit -Dgold_hit=whole_hit \
  tests.c out/client.c "$d/run/whole.o" -o testmatch
for name in fit hit
do
    "$laser" query entry line.lsrk "$q/$name.lsrm" --symbol-prefix whole_ \
      --require-linked-entries testmatch --json >"$name.json" || exit 1
done
./testmatch
```

The second invocation compiles the generated client with only the
external names changed. The experiment explicitly supplies the
previously compared object. No proof of that substitution follows.

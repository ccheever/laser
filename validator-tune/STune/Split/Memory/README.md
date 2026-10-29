# Memory row

[inferred] `Proof.lean` is the independent proof entry point for
`STune.Split.Memory.proof : STune.Split.MemoryRow`. `Path.lean` follows the
actual clean instruction list. `Semantic.lean` composes real scalar, memory
and control steps. `Bytes.lean` retains ordinary bytes and initialized ghosts,
excluding saved-link slots; `Links.lean` gives those slots code-address
meanings. `SourceFacts.lean` and `Footprints.lean` recover actual read
provenance and the guarded pool bound from the earlier cleanup proof.

[inferred] `ScalarReplay.lean` materializes ordinary register expressions at
each step. `Metadata.lean` checks their instruction forms, fresh-name stability
and boundary equalities. `FiniteG00.lean` through `FiniteG15.lean` close all
964 block checks in small kernel reductions. The replay follows actual call
edges and conservatively admits all 21 call continuations at a return.

[observed] The proposal input is generated inside this directory's ignored
`raw/` directory. From the repository root, regenerate it with:

```sh
python3 validator-tune/STune/Split/Memory/scalar-demand.py
```

[observed] This reads the existing frozen `validator-tune/raw/tune/` evidence.
The required output is `raw/scalar-demand-all.json`, SHA-256
`9f074f346c5a01eefe94715eb08b81b13696f9b089e9b3c5fb09176cd915963f`.
The other generated demand variant is unused. JSON is untrusted proposal
syntax: the graph, complete symbolic execution and resulting semantic proof
are independently kernel-checked.

[observed] Verification entry points, run from `validator-tune/`, are:

```sh
LAKE_JOBS=1 LEAN_NUM_THREADS=1 lake env lean -M 30000 STune/Split/Memory/Axioms.lean
LAKE_JOBS=1 LEAN_NUM_THREADS=1 lake env lean -M 30000 STune/Split/Memory/Audit.lean
LAKE_JOBS=1 LEAN_NUM_THREADS=1 lake env lean -M 30000 STune/Audit.lean
```

[inferred] Compile imported new modules sequentially before those commands.
`Proof.lean` imports every required proof helper; `Axioms.lean` prints its
actual axiom closure, and `Audit.lean` checks every owned memory declaration
and the closed row's execution dependencies. The frozen package defaults do
not import this independent lane's new entry point. See `REPORT.md` for the
actual results and timestamps. No shared module or frozen row is edited.

# Layout-dscan kernel diagnosis

[observed] Scratch sibling package for lane sc-ck1k. It requires only the built
`../validator-layout` path package. Existing validator sources and builds are
read-only inputs. The report is [KERNEL-1K.md](../showcase/checking/KERNEL-1K.md);
raw evidence is in root-ignored `../raw/ck1k/`. No commit is made by this lane.

[observed] `run.py` executes every Lean command under the required external
40 GB guard, sets both Lean/Lake thread limits to one, samples aggregate RSS,
records uptime and concurrent-work ledgers, and enforces the original
2026-11-03 03:40:41 UTC hard stop. Reproduction after that deadline requires
an explicit new time box in the script and fresh raw tags. The complete actual
argv/cwd/environment ledger is `raw/ck1k/command-ledger.json`.

[observed] Compile **only these modules**, using `lake env lean -o`; do not ask
Lake to build dependencies. The seeded manifest lists the existing local path
closure, avoiding dependency resolution or a network update. From this directory:

```sh
python3 generate.py
mkdir -p .lake/build/lib/lean/Diag1k
python3 run.py TAG lake env lean -o .lake/build/lib/lean/Diag1k/MODULE.olean Diag1k/MODULE.lean
```

[observed] Dependency order is Physical → Probes; LiteralMacro → Gather → Extra;
FrozenForms → Parameterized → FinalReps; FrozenForms/Gather → FrozenProbes;
DeadReuse; FrozenProbes/DeadReuse → SourceReuse. The inspector, counters,
measurements and audits are run directly with `lake env lean --run`, except
Stats, which uses compiled `#eval` only to count source-level operations/data.

[observed] `Measure.lean` times exactly `Kernel.Environment.addDeclCore` against
an imported environment. `prop` mode checks an ordinary decide/reflexivity proof;
`copy` mode checks the original stored declaration under a fresh name. Neither
mode creates authenticated cache entries. Every split part is an independent
process. Compiled literal macros propose data; they supply no proof.

```sh
python3 queue.py
python3 extra-queue.py
python3 repeat.py
python3 run.py TAG lake env lean --run Diag1k/Measure.lean TARGET prop NAME
python3 run.py TAG lake env lean --run Diag1k/Measure.lean TARGET copy NAME
python3 run.py TAG lake env lean --run Diag1k/HelperCost.lean
python3 run.py TAG lake env lean --run Diag1k/Audit.lean TARGET DECLARATIONS...
python3 context.py
python3 project.py
python3 render.py
```

[observed] `queue.py` retains a deliberately false word-equality probe as a
negative observation: an unchanged block can contain a relocated PC-relative
instruction. A failed proposition supplies no successful kernel measurement.
Early failed/interrupted experiments remain in the command ledger. The final
source modules compile, and the representative proof statements compare equal
with standard axioms only.

[inferred] `project.py` is an explicit conditional model, not a measured full
replacement. It retains untouched 0b weights/dependencies, charges new helpers,
adds real source-certificate dependencies for deadness reuse, and splits large
universal units into proposed smaller facts. Prices and uncertainty belong to
the report; no T1 acceptance claim follows from its output.

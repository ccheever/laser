# Local boundaries and redundancy pilot protocol

Protocol written before validation or compiler trials, 2026-10-20.

<!-- @ref LLP 0006.037#first-experiments-and-falsifiers — matched context arms -->
<!-- @ref LLP 0006.039#first-measure-the-proposed-rejection-boundary — checking versus authoring -->

[confirmed] User authorization, delegated by the parent session, covers bounded
local experiments for LLP 0006.037 and 0006.039. No Laser compiler is implemented.

Six synthetic tasks cover an application ledger, retained callback, binary codec,
wire duration, resource cleanup, and handle transfer. Each is a requirements edit
or state transition implementation. These are product-shaped examples, not
measurements of exact2, snapback4, or Exposé production code. All trials require
a strict JSON program in a bounded expression language; submitted source is
never executed. Expected results are independently hand-tabulated fixtures.

`suite.py` exports `cases()`, `grade(case_id, response_text)`, and `validate()`.
Importing it performs no I/O or trials. Run `python3 suite.py` to validate the
oracle and wrong-answer controls. Validation is deterministic checker evidence,
not model success evidence. The parent runner will freeze source hashes before
fresh, isolated, no-tool model sessions and store unedited responses, elapsed
time, available token accounting, and exact prompts. No model call occurs here.

The 18 cases use three matched text-only arms:

| Arm | Contents | What the comparison can test |
| --- | --- | --- |
| ordinary | Complete relevant rules plus explicitly irrelevant repository facts | Reading a complete conventional task packet |
| curated | Identical relevant rules; explicit list of irrelevant omissions | Manual retrieval/presentation benefit |
| explicit | Identical relevant rules organized as a local boundary with role and unit labels | Explicit interface presentation beyond curation |

All arms have the same evaluator, variable names, requirements, helpers, and
acceptance oracle. No arm withholds a behavioral obligation. The explicit arm
does not receive a compiler or stronger static rejection rule. It combines
presentation of roles, units, and footprint; this small pilot cannot separate
their individual effects. Curated packets are authored manually. Their
preparation cost is unmeasured and cannot be credited as free automation.
There is no compiler-derived retrieval arm, no body inspection, and no repair
turn in this bounded pilot. The six tasks are a smaller subset of the RFC's
proposed 24-task study. One observation per cell cannot establish an advantage,
uncertainty, transfer to real source editing, or model-family effects.

The DSL generates bounded pure state transitions over scalar inputs. It supports
JSON scalar literals and arrays `['get', name]`, `['if', condition, yes, no]`,
`['eq', a, b]`, `['lt', a, b]`, `['le', a, b]`, `['and', a, b]`, `['or', a, b]`,
`['not', a]`, `['add', a, b]`, `['sub', a, b]`, `['mul', a, b]`,
`['div', a, b]` (integer floor division), and `['band', a, b]`.
The only outer form is `{"fields": {output_name: expression, ...}}`.
Output keys must be exact. Booleans and integers are distinct; there is no
coercion. Programs have at most 500 nodes, depth 40, and 32 KiB input. Integer
results are bounded to signed 64-bit magnitude. Variables, operations, arities,
and field names are checked before evaluation. No loops, imports, calls, file
access, network, or source execution are available. Fixed fixtures assess
behavior, not textual equality; fixture overfitting remains possible.

`rust_matrix.py` separately runs the installed `rustc` sequentially, recording
actual PID, argv, exit code, timing, stderr, and runtime results in
`rust-results.json`. Build outputs are temporary beneath ignored `.build/`.
Correct unusual calls are paired with invalid calls. Results distinguish
compile rejection, checked conversion rejection, behavioral detection, and an
error undetected by the relevant static mechanism. Record fields do not
statically distinguish same-typed roles; nominal wrappers do not prove which
same-domain value is intended. Checked conversions enforce their stated domain
rule, not user intent. This matrix does not measure agent writing, repair cost,
Laser layout/ABI, compiler performance, or executable overhead.

Before reporting: validate controls, execute Rust matrix, inspect every row,
record source hashes and machine metadata, and run the repository check after
adding these files. Do not infer agent performance from injected mutations.

# contract/certify-validator in Laser K

## Interface and ownership

K names use the `cv_` prefix. Schema names denote checked values in the local document store. Fields and variant names follow Rust with its serde renames. Module reexports share the same entries.

| Rust | K counterpart | Owner |
|---|---|---|
| SAFE_INT_MAX, SAFE_INT_MIN | cv_MAX and negative counterpart | K binary64 integral limits |
| VarDomain, LinearIneq | cv_domain_wire and cv_ineq_wire | K domain lookup, terms and signed two-limb integers |
| ArithOp, SafeArithCheck | cv_op, cv_check_wire and cv_arith | K bound refinement and checked arithmetic |
| SplitRule, CertNode | cv_rule, cv_nodes, cv_split and cv_leaf | K branch assumptions, stack and rollback |
| Certificate, validate | cv_wire and cv_validate | K header, premises, step budget and proof rules |
| Validated, ValidationError, Display | cv_validate writes obligation and steps_checked or error text | K result publication |

## Calling K

`cv_run(t: Slice[u8], edit s: Slice[u32], edit tmp: Slice[u8], edit d: Slice[u8]) -> u64`

The caller lends UTF-8 JSON bytes in `t` and three disjoint, exclusive buffers. K validates UTF-8, allocates a flat tree in `s`, runs the operation and counts output bytes even after `d` fills. A zero return rejects the input. All one bits mean the workspace ran out. Otherwise subtract one for the required byte count, including for domain errors. Publish that many bytes of `d` only if they fit. On shortage discard the entire attempt and retry with larger buffers. On a trap discard the attempt with unknown charge. The caller accounts for the call and releases all buffers. K retains no references or heap state.

Pass a Certificate object directly. K checks its shape using `tmp` as a disposable encoding sink, then uses space after the tree for branch assumptions, coefficient accumulation and equality search. A valid proof yields the JSON pair `[obligation,steps_checked]`. A rejected proof yields the validation error text. For a wire round trip use a type and value, for example `{"wire":"ArithOp","value":"Add"}`. The integration adapter retains the Rust type declarations and converts the returned pair or text to the pinned Result type.

## Reproduction

```bash
source /home/ccheever/k-port/lanes/api-small/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/contract/certify-validator"
./check.sh
./check.sh bench
```

The check joins K modules in the order in `oracle/check.py`, regenerates the Rust vectors offline, compares them with `oracle/vectors.jsonl` and writes `evidence.json`. Each vector stores the input object and the exact answer string or null. Use the generator in `oracle/cases.py` for examples. The native, Wasm, three-arm, mutation and integration runs use the lane scratch tree. The independent bench command times the first vector and leaves evidence unchanged.

The harness has 424 source lines directly in `oracle/`. The integration adapter has 87 in `oracle/adapter/`. These physical counts include Python, JavaScript and Rust, excluding manifests, lockfiles, generated bindings, data and the 7-line shell launcher. None count toward coverage. Rust and serde run in the test scaffolding. K implements the concrete wire formats used here.

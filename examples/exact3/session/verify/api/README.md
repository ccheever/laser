# session/verify/api in Laser K

## Interface and ownership

K names use the `sv_` prefix. Schema names denote checked values in the local document store. Fields and variant names follow Rust with its serde renames. Module reexports share the same entries.

| Rust | K counterpart | Owner |
|---|---|---|
| Fact, ALL, name, Display | sv_fact and sv_fact_id | K V4 order and names |
| Merge, Walked, Display, Evidence, of, kind | sv_walk, sv_evidence, sv_provenance | K merge, cut, degradation and evidence tags |
| Never, Proof, Proved | no constructor or wire tag | K excludes impossible evidence |
| Validation, termination, frame, linear_cert, vm_lowering, validator | sv_validator and sv_validator_id | K closed validator names |
| Counterexample, replayed, Replayed, observed, with_test_contract | sv_replay with optional observations and test | K compares state keys, recorded sequences, observations and checkpoints |
| Outcome, Claim, held, refuted, unknown, authored, assuming | sv_claim with a verdict tag | K joins validated outcome, detail and ordered assumptions |
| Claim::fact, outcome, assumes, detail, verdict, Display | named fields and sv_claim with display | K immutable claim and formatter |
| Scope, as_str, DeferredObligation, VerifyInvocation, GameArchLeg | sv_scope, sv_receipt, sv_dispatch and sv_game | K validated options and ordered lists |
| ExecutionOutcome, CoverageOutcome | execution and coverage fields | K independent verdict axes |
| Receipt, new, with_properties, with_scope | sv_receipt with optional scope, properties and deferred obligations | K validates multiplicity, orders facts, counts both lists |
| host_unavailable, for_game_lane | sv_game in both modes | K creates seven claims and host or digest evidence |
| scope, deferred_obligations, execution, coverage, claims, verdict, world, properties, claim, exit_ok, Display | named fields, V4 index, sv_exit_ok, sv_verdict and sv_receipt with display | K canonical receipt, lookup, exit and rendering |

## Calling K

`sv_run(t: Slice[u8], edit s: Slice[u32], edit tmp: Slice[u8], edit d: Slice[u8]) -> u64`

The caller lends UTF-8 JSON bytes in `t` and three disjoint, exclusive buffers. K validates UTF-8, allocates a flat tree in `s`, runs the operation and counts output bytes even after `d` fills. A zero return rejects the input. All one bits mean the workspace ran out. Otherwise subtract one for the required byte count, including for domain errors. Publish that many bytes of `d` only if they fit. On shortage discard the entire attempt and retry with larger buffers. On a trap discard the attempt with unknown charge. The caller accounts for the call and releases all buffers. K retains no references or heap state.

Use `op` with `walk`, `evidence` or `claim` and a nested `value`, or supply top-level fields for `invocation`, `replay`, `receipt`, `unavailable` and `game`. The last two construct an intermediate receipt in `tmp`. The `display` flag selects text and `exit` requests the receipt exit decision. Read immutable fields from the published JSON. For example, the claims array is indexed in Fact order. The scalar `sv_evidence` returns 0 for an invalid merge, 1 for exhaustive evidence and 2 for tested evidence.

The wire harness checks every object with a `merge` field for unsigned 32-bit `depth` and `deepest` values when present. K makes the same check across the request before replaying claims or checking fact counts. An out-of-range width returns zero even if a different claim fails to replay. Walk and session state keys use all 64 bits.

The integration adapter retains Rust public types, field accessors and generic value packaging. The caller supplies equality of opaque observations for `observed<T: Eq>`. K checks input sequences, state keys, observations and the attached contract before publication. Test-only deserialization marshals checked values back into the API.

## Integration scope

This is a rung 2 port. In the integration experiment Rust retains Fact name and Display, scope and validator access, evidence kind, simple claim constructors and verdict, Receipt new and with_properties, and field getters. Their K representations and operations are listed above. Stored counterexamples reach the display adapter as previously checked values with recorded inputs equal to inputs and both states set to zero. The primary vectors exercise invalid replays directly, including nested claims, properties, and receipts with more than one problem.

The dependent exits 101. The check reruns the failing tests against stock Rust. After a full run, `./check.sh stock` repeats that control alone. Use a short writable `TMPDIR` for the dependent's Unix socket names. The default is `$CARGO_TARGET_DIR/tmp`. See [research.md](research.md) for the six failures.

## Reproduction

Set `RUSTUP_TOOLCHAIN=1.100.1`, `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR`, `RUST_TREE` and `CARGO_TARGET_DIR` in the environment. Use the pinned Rust toolchain and a populated offline Cargo cache. The check obtains the compiler revision from its checkout and records the binary hash and rustc version. Provide the reference pin via `KPORT/exact3-pin` or `EXACT3_PIN`. A standalone compiler also needs `KPORT/compiler-pin` or `K_PIN`. Wasm execution needs wasm-ld and Node.

```bash
cd examples/exact3/session/verify/api
./check.sh
./check.sh bench
```

The check regenerates 141 stock input and answer pairs, compares their bytes to `oracle/vectors.jsonl`, joins the committed K, and writes [evidence.json](evidence.json). Build and integration outputs live under `CARGO_TARGET_DIR`. The independent bench command times the first vector without rewriting evidence. See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for regression cases and the Rust-free K probe.

The harness has 914 source lines directly in `oracle/`. The integration adapter has 176 in `oracle/adapter/`. These physical counts include Python, JavaScript and Rust, excluding manifests, lockfiles, generated bindings, data and the 14-line shell launcher. None count toward coverage.

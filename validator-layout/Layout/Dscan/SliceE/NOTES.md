# Slice E: dscan layout endpoint

[observed] Work began with `date -u` at **2026-11-01T17:01:42Z**.
The frozen `SPLIT.md` was read in full, followed by `Checker.lean`,
`Relation.lean`, `Slices.lean` and `Assembly.lean`, in that order.

[observed] The exported theorem is exactly:

```lean
Layout.Dscan.SliceE.proof : Layout.Dscan.EndpointSlice
```

[observed] It has no extra hypotheses. Its complete printed axiom inventory
is **`propext`, `Classical.choice`, `Quot.sound`**. The proof establishes both
the original run's observation and `ABIFrame` from the original target
entry snapshot.

[observed] Only these new source/document files are delivered:

- `Endpoint.lean`: reusable input, kept-byte and external-link lemmas,
  followed by `endpoint : EndpointSlice`.
- `Proof.lean`: exports `proof : EndpointSlice` and prints its axioms.
- `NOTES.md`: this handoff.

[observed] The imports are the frozen `Layout.Dscan.Slices` and the narrow
`SPromote.ObservationInput` and `SPromote.ProtectedMemory` modules. No audit
umbrella or other lane's proof is imported.

[observed] The reusable local lemmas are:

- `same_observation_input`: equality of the fixed-region lists determines
  equal token/refusal pointers, token capacity and source length.
- `kept_nonframe`, `token_kept`, `refusal_kept`: contract disjointness and
  `SPromote.ProtectedMemory.link_bounds` place all observed output bytes in
  the exact frozen `KeptByte` domain.
- `resume_external`: partition bounds put every old internal BL continuation
  inside the complete old image; the admitted external return is outside
  it. Thus relating the restored old LR determines the target LR exactly.

[observed] `endpoint` uses `Typing.terminal` for the observed and ABI scalar
registers, `SPromote.Observation.checked` for output bytes and initialized
bits, and `SPromote.ObservationInput.checked` for the paired entry fields.
SP and every vector register are transported through `Related.state`;
the old completion's ABI and pairing fields connect them to the original
target snapshot.

[observed] The scoped `llp-orient` context is:

- Scope: only new `Layout/Dscan/SliceE/` files; no existing source edits.
- Foundation: empty. The root LLP and current working set are Draft.
- Governing references: LLP 0002.003 §3.1 (canonical theorem/trusted base),
  §3.3 (same output observation and completion boundary), and
  LLP 0002.003.001 §7.14 (proved dscan image), §7.17 (frozen layout tasks).
- Active task constraints: the exact frozen statement and relation bind
  this proof; no statement weakening, new process apparatus, new axiom,
  or independent execution witness is introduced.
- Open risks: the other slices and literal checker instance remain outside
  this lane. This endpoint theorem alone does not prove the headline.
- Likely document updates: only the orchestrator's eventual slice inventory.
- Hand-off: none required for LLP maintenance.

[observed] The first elaboration reported two local `decide` goals whose
expected types still mentioned a local region. Reducing each goal to its
concrete buffer-role inequality fixed them. The corrected endpoint build
passed in **2.3 s**, and the first exported proof build passed in **1.8 s**;
both used less than **2.9 GB** reported peak process RSS.

[observed] Every Lean command ran inside `validator-layout/`, serially, with
`LAKE_JOBS=1 LEAN_NUM_THREADS=1`, the required `lean-guard.py` wrapper,
`lake --offline env lean -M 30000 -j 1`, and explicit module output paths.
The final clean-build logs are `raw/E-endpoint-clean.log` and
`raw/E-proof-clean.log`. No commit or repository-wide npm check was run.

[observed] Final verification finished by **2026-11-01T17:06:13Z**, elapsed
**4 min 31 s**. With this lane's two compiled outputs removed first, the
clean endpoint build passed in **2.0 s** (peak **2.88 GB**) and `Proof.lean`
passed in **1.7 s** (peak **2.84 GB**), printing only the three standard
axioms above. The four frozen statement/module hashes match `SPLIT.md`.
Git reports only the new `SliceE/` directory; existing tracked files are
unchanged. Each delivered file is below the 1,500-line limit.

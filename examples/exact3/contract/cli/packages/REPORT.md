# Contract CLI packages

Partial port at Exact3 fa6a2bcc0b and Laser 3214567e49. The stock
and linked suites both exited 101. Neither the crate nor this group
reached rung 3.

| Highest evidence | Files | Assigned Rust lines | Scope |
|---|---:|---:|---|
| 3 | 0 | 0 | No full replacement |
| 2 | 7 | 2,486 | 159 complete, 2,327 in five partial files |
| 1 | 1 | 1,291 | All 16 packages.rs cases reached K |
| 0 | 2 | 1,403 | Incomplete design and icon traces |
| Total | 10 | 5,180 | Assignment counts from BRIEF.md |

The counts measure whole assigned files. Only json.rs and
permissions.rs have complete K ownership. Five sources have
differential evidence for the operations in coverage.csv.

## Checks

* With RUST_TREE pointing to a nonexistent directory, `./check.sh k`
  passed all seven native and three Wasm builds and their tests.
* `npm run check` passed, including 22 budget tests, issue formatting
  and 2,371 references in the repository metadata check.

* The seven release builds and three Wasm links passed Lean checking.
  Approved and residual counts are per build in evidence.json.
  Inputs include shared code, so these counts overlap.
* The oracle reproduced 455 records including file capture steps and
  the file refusal string. There were 100,000 additional seeded JSON
  type comparisons and 19 rejected adapter bypass controls.
* All 450 tests passed on native optimized, ASan/UBSan and Pilot.
  The three Wasm links ran 225, 162 and 63 of the same tests.
* Of 176 seeded mutations over 12 sources, 167 were refused.
  Nine survived and have equivalence reasons in mutation-survivors.tsv.
  No timeout was credited. This sample leaves untested mutations.
* Five JSON batches agreed on checksum 640000. Median elapsed time
  was 33.2 ms in Rust and 97.4 ms in K, with median peak child RSS
  10,752 KiB for each. The baseline covers the predicates only.

The differential, per-test JSON verification and integrated phases
ran separately under the same pins. The default check.sh repeats
them in order. The suite used all five integrated libraries. The
provider and shape libraries and the schema operation query have
differential evidence only.

## Failures and missing work

Both arms of `cargo test --offline --locked --no-fail-fast -p contract
-p exact-agent-mcp -- --test-threads=2` had 2,273 passing, 118 failing
and four ignored Contract tests. All 19 exact-agent-mcp tests passed.
No failing names changed. Of 55 assigned cases, 51 passed. Three
packages.rs cases printed `core boot refused: Refused(Fault(MalformedStyle))`
at lines 308, 518 and 707. Line 1068 printed
`Frame { x: 0.0, y: 0.0, width: 0.0, height: 0.0 }`. Both full failure
lists and the captured panic excerpts are in evidence.json. The
initial filtered stock suite had 123 passes and these same four
failures. An earlier concurrent run also had a child launch failure
and an E0460 crate version conflict. Both cleared after isolating
the reference build. The separate Wasm links resolved LSR0203.
Research records the original failing provider and mutation checks.

K still needs a complete declaration and module policy pass, target
preflight, workspace and capture lease integration, implementation
resolution, target merging, local schema decoding, view layout
classification and publication of the final typed objects. Targets,
graph and analysis have no group implementations at the last merge.
The module and path helpers that are available are staged in scratch.
Coverage of the icon and design cases needs graph and watch observations
beyond the placement predicate. The 16 package cases issued 3,182
binding probes, 11 of 15 design cases issued 112 and 10 of 21 icon
cases issued 77. A missing trace cannot prove which stage stopped
a case. The latter two files have no replay claim.

Next, join the shape rows to the syntax document and implement the
remaining declaration policies with the target requirements and
diagnostic producers. Add graph and watcher traces before claiming
the remaining test cases. Repeat the two full suites when the
baseline failures are resolved.

# Rung 0 — friction classification and change list

Source: `laser/DIARY.md` (Laser arm, codex gpt-6.1-sol high, fresh author with README,
examples minus the key encoder, `std/prelude.lsr`, `bin/laser`), `rust/DIARY.md`
(same model and effort), the orchestrator's own friction writing the withheld
fixture, and `measures.jsonl`. Classification per LLP 0008 §3.6.

## Friction entries, classified

| # | Time | Entry (abridged) | Class | Incumbent hit it? | Goes to |
|---|---|---|---|---|---|
| F1 | 09:59:17 | `as` from `i53` to `u8` rejected: E_TYPE_MISMATCH "as may fail converting i53 to u8; use u8.try_from(x)"; author expected the range `2..256` to bound it | Unfamiliarity (the diagnostic named the fix; author did not know `as` is only for conversions that cannot fail) | No | Guide §integers |
| F2 | 09:59:30 | Checker accepted `n >> 56 & 255` with `n: i64`; Pilot trapped E_TYPE_MISMATCH "expected matching numeric operands" in five tests; author annotated every shift count and mask | Tooling: a checker/Pilot divergence (the checker accepted what Pilot refuses) | No | **Bug B1** |
| F3 | 10:00:01 | `laser build --target native` rejected `bytes.view`, `view.to_list`, `int.try_from`, `list.slice` with E_UNSUPPORTED; test-only helpers were lowered too | Expressiveness: four `E_UNSUPPORTED` reaches; plus Tooling: `build` lowers test files | No | **Build queue Q1**; **Bounded C1** |
| F4 | 10:01:00 | `laser build` writes to an external temporary directory by default; `--out` needed to keep output local | Tooling | No | **Bounded C2** |
| F5 | 10:01:20, 10:01:31 | Native build rejected `bytes.len` then `string.byte_len`; author abandoned the allocation-removal experiment | Expressiveness: two more reaches | No | **Build queue Q1** |
| F6 | 10:01:31 | `laser fmt` removed an explanatory comment | Tooling: the formatter loses source | No | **Bug B2** |
| F7 | 10:01:44 | A `sed` slip removed a loop header; one E_UNEXPECTED_TOKEN plus six consequential E_UNRESOLVED_NAME and one E_CANNOT_INFER | Author error; the cascade is a diagnostics-quality observation | n/a | Candidate C4 (weak) |
| F8 | orchestrator | A `match` arm `Some(b) => assert b < enc,` is a parse error: `assert` is a statement, arms take expressions or blocks | Unfamiliarity | n/a | Guide §match |

Lookups: L1 (09:58:01) package-wide names with no imports, derived enums,
checked casts, `inout` without a call-site marker, UTF-8 validation, slice
conversion; found in the examples and prelude, no guide existed. L2 (10:01:00)
`--out` found in `--help`. Both feed the guide. Pleasure: P1 (10:00:01) all
eight Pilot tests passed once operand types were explicit; the Rust author
recorded first-try success with zero diagnostics.

## Measurements that matter (medians; load average 130–220 throughout)

| Metric | Laser | Rust | Ratio |
|---|---|---|---|
| Wall-clock to green | 214 s | 43 s | 5.0 (descriptive; familiarity-dominated) |
| Author process lifetime | 289 s | 140 s | 2.1 |
| Input tokens (cached) | 1,240,350 (1,183,232) | 184,719 (164,480) | 6.7 |
| Output tokens | 8,156 | 5,492 | 1.5 |
| Distinct diagnostics hit | 11 | 0 | — |
| Withheld defects | 0 | 0 | — |
| Benchmark wall, native C / Rust emit | 67 / 51 ms | 39 ms | 1.7 / 1.3 |
| Benchmark wall, Pilot | 13,234 ms | — | interpreter line |
| Cold compile | 1,576 (C) / 2,965 (Rust emit) ms | 2,975 ms | 0.5 / 1.0 |
| Binary | 37,864 (C) / 486,856 (Rust emit) B | 450,864 B | 0.08 / 1.08 |

The input-token ratio is the cost of the author reading the prelude and
examples that a guide should replace; the output-token ratio (1.5) is the
nearer measure of how much more code and repair the Laser arm needed.

## Change list

| Id | Bin | Change | Evidence | Metric it should move | Displaces or justifies |
|---|---|---|---|---|---|
| B1 | Bug | Checker and Pilot agree on untyped integer literals beside a typed operand in shift and bitwise expressions | F2 | diagnostics_hit; wall_to_green | Removes a trap path from Pilot for checked programs |
| B2 | Bug | `laser fmt` preserves `//` comments | F6; LLP 0001.002 defines them | authoring quality | The printer's "comments deliberately absent" rule |
| C1 | Bounded | `laser build` lowers only the program, not `test` blocks and test-only helpers in `tests.lsr` | F3 | wall_to_green on native | None; a build should not require tests to lower |
| C2 | Bounded | `laser build` defaults `--out` to `<package>/target/native/` and prints the path | F4 | lookups | None |
| C3 | Bounded | `docs/laser-guide.md`, the user's guide to the v0 subset, written from L1, L2, F1, F8; linked from the README; shipped to every later author | L1, L2, F1, F8 | tokens_in; lookups | Replaces the author's reading of the prelude and examples |
| C4 | Candidate | Suppress name-resolution and inference diagnostics that follow a parse error in the same file | F7 (one event, author-caused) | diagnostics clarity | Not acted on: one occurrence |
| Q1 | Build queue | Native lowering of the bytes and string library surface the arm reached for: `bytes.view`, `view.to_list`, `bytes.len`, `string.byte_len`, `list.slice`, `int.try_from` | F3, F5 | capability; native coverage of conformance fixtures | Moves ahead of objects in the queue: small, and every bytes-shaped program needs it |

Directional: none. Panel: not convened for this rung.

## Dispositions

B1, B2 dispatched to Sol lanes (`lane-shift`, `lane-fmt`) with two-family blind
review to follow. C1, C2 dispatched after the lanes return (same CLI crate).
C3 written by the orchestrator in this rung. Q1 is the first build (§4).

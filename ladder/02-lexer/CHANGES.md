# Rung 2 — friction classification and change list

Sources: the Laser and Rust construction diaries (`codex gpt-6.1-sol`, high,
both arms; rung 2 rotated the author family back to GPT), the orchestrator's
own friction, and `measures.jsonl`. The Laser author tagged frictions with
the §4.8 attribution lines, as C14 asked.

## Friction, classified

| # | Arm | Entry (abridged) | Author's tag | Class | Goes to |
|---|---|---|---|---|---|
| F1 | Laser | Seven `E_UNEXPECTED_CHARACTER` "newline terminates statements; Laser has no `;`" on the first check | prior-clash | Unfamiliarity (the diagnostic named the rule) | guide already says it; nothing |
| F2 | Laser | `E_EFFECT_NOT_DECLARED: pub signature must declare its effects: ! {alloc, trap}` | lookup | Unfamiliarity; the diagnostic gave the row | nothing |
| F3 | Laser | `laser build --target native` panicked: "index out of bounds: the len is 0 but the index is 0" at `lower/control.rs:338`; eleven attempts over four minutes to route around it, none worked | tooling | **Bug**: the compiler panicked on a checked program | **B3** (lane `lane-control`) |
| F4 | Laser | `laser run` with a relative `LEXER_INPUT` path: `E_UNWRAP_ERR: FsError.3()` acquiring the directory; the absolute path worked | tooling | Tooling: anchored path resolution refuses a relative path, and the error names no reason | **C15** |
| F5 | Laser | `Console.print` writes exactly its argument, no newline; the JSON lines came out concatenated | — (surprise) | Unfamiliarity; an API shape | guide (**C16**: document, or add `println`) |
| F6 | Laser | A hand-counted benchmark checksum was wrong; the assertion message gave the subexpression values | prior-clash | Author; the diagnostic worked | nothing |
| F7 | Laser | `rm -f` refused by the author's sandbox | — | Sandbox, not Laser | nothing |
| F8 | orchestrator | The spec named the package directory `laser/` while the task said `exact_lexer/` | — | Spec | fixed in the task text |

The Rust author's diary recorded one compiler diagnostic, tagged language:
`E0382: use of partially moved value` when a match arm bound the `String`
out of a token's kind while the token was still used; fixed by borrowing.
It was green at 245 s.

## Construction (descriptive; one author per arm)

| Metric | Laser | Rust | Ratio | Incumbent |
|---|---|---|---|---|
| Wall-clock to green | 554 s | 245 s (diary) | 2.3 | — |
| Author process lifetime | 619 s | 284 s | 2.2 | — |
| Input tokens (cached) | 2,095,878 (2,022,656) | 381,904 (358,400) | 5.5 | — |
| Output tokens | 16,966 | 8,182 | 2.1 | — |
| Distinct diagnostics hit | 16 (11 the same panic) | 1 | — | — |
| Public goldens | 23 of 23 | 23 of 23 | — | oracle |
| Withheld goldens | 9 of 9 | 9 of 9 | — | oracle |
| Benchmark, 330 KB input | 8,443 s on Pilot (2 h 21 min; output identical) | 480 ms | ~17,600 | 938 ms (dump tool, buffered) |
| Benchmark, 33 KB input | 117.9 s on Pilot | 55 ms | ~2,100 | 44 ms |
| Native build | panics (B3) | — | — | — |

Both arms reproduced the incumbent byte for byte on the 24,400-line
benchmark input. Five of the Laser author's extra minutes went to the
native panic; the Laser program itself was green at nine minutes.

## Change list

| Id | Bin | Change | Evidence | Metric | Displaces or justifies |
|---|---|---|---|---|---|
| B3 | Bug | The native lowering must not panic on a checked program; the lexer must build natively or be refused with a named construct | F3 | capability (native lexer); diagnostics_hit | None |
| C15 | Bounded | `caps.fs.read_dir` under `laser run` resolves a relative path against the working directory, or its error says that paths must be absolute and why | F4 | lookups | None |
| C16 | Bounded | Guide: `console.print` writes exactly its argument; consider `println` in the prelude (one item) | F5 | lookups | One prelude item, justified by every program that prints lines |
| Q2 | Build queue | What the lexer needs natively, in the order the lane's probes found it: `f64` (`Float(F64)` in enum payloads and arithmetic), `string.split`, `string.starts_with`, `string.ends_with`, `list.last`, `list.pop`, the `Number` lexeme type and JSON `Value`, `env.get`, and the `Dir` filesystem capability | F3; the lane's probes after the panic fix | capability (native lexer: 0 of 23 goldens today) | Ahead of generics in the queue: a compiler-shaped program is blocked on strings and floats before anything else |

Directional: none. Carried: C5, C6, C7, C13 (to the rung 3 retrospective).

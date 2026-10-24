# Rules

**Laser targets exact2, snapback4, and Exposé: safe, fast code; short agent loops.**

Adapted from ccheever/cdcstack. Each rule is **[check]** (automated) or
**[review]** (requires judgment). Product targets are provisional while Laser
has no runnable implementation.

## Budgets — every budget is a trade

- **5 blocking checks, 60s total.** A sixth requires deleting one in the same change. **[check]**
- **15 documents in the working set** (`llp/current/`). A 16th displaces one link. **[check]**
- **10 documents in the foundation** (`llp/foundation/`). Keep the kernel sufficient and small; the corpus is uncapped. **[check]**
- **This file: 700 words.** Growth requires deleting or automating a rule. **[check]**
- **1,100 words per skill.** On-demand instructions still cost attention. **[check]**
- **1,500 lines per source file.** Generated files are exempt; build them instead of committing them. The ladder's archived author programs (`ladder/*/changes/`) are frozen evidence, not maintained source, and are exempt. **[check]**

## Loop shape

- **Every check reports all failures in one run.** No fail-fast gates. **[check]**
- **Nothing blocks on verification slower than 60 seconds.** Run slower checks asynchronously, attributed to the breaking commit. **[review]**
- **Fix loops get 3 rounds.** Then escalate or reduce scope. **[review]**

## Time budgets

| Measurement | Budget |
|---|---|
| Incremental rebuild after a one-line edit | 15s |
| Test what you just changed | 30s |
| Blocking gate suite | 60s |
| Full build, warm cache | 5 min |
| Pilot: evaluate a small pure expression in an already-warm session | 100ms |

The Pilot target is an initial adoption assumption based on LLP 0001's fast
feedback goal. Measure it once Pilot exists, including evaluation and returning
the result, excluding session startup. No compiler performance is claimed today.
Only the repository gate is measurable now; the other rows guide implementation.

## Scope

- **`NOT-DOING.md` is binding.** Expanding current scope requires saying what it unblocks and what gets deferred. **[review]**
- **Delete; don't deprecate.** No legacy Laser-version shims before 1.0. This does not waive interop or existing application wire/storage compatibility. **[review]**
- Build ahead when possible. Laser's planned comptime and Pilot interpreter are intentional execution models, not violations of this rule. **[review]**
- **A new implementation spec needs an implementer and a date.** Unassigned exploration remains a Draft RFC, not a binding spec. **[review]**
- **Only implemented specs bind.** A proposal with no running code cannot block a change or justify a check. **[review]**

## Agents

- **Agents remove apparatus freely and add none without explicit human approval.** Adding checks, scripts, registries, configuration, or design docs requires authorization. The initial cdcstack adoption and design migration were explicitly requested. **[review]**
- Keep skills local to this project. Never silently update user-global installations. **[review]**

## Shared machines

- Reuse warm worktrees, one lane each; do not clone fresh for routine work.
- Never `git stash`; shared worktrees share its stack. Use a temporary commit.
- Kill only PIDs recorded at launch, never by name or pattern.

## Blocking checks

`caps`

One gate runs budget checks, caps tests, issue validation, and LLP validation via
`npm run check`. Add build/test/lint only when there is implementation to check.

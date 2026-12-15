# Incremental column and wrapped row patches

Run `./patch/check.sh` from the flex directory. It builds a native
binding, checks both targets through Lean, captures the original Rust
tests and three supplemental tests, and compares their exact sorted
projections with [the fixture](oracle/patch.xz). The replay runs on
Wasm, optimized native, sanitized native and the Pilot. The linked
tests use the original suite, with a second release run that disables
the patch binding and must fail. Use `./patch/check.sh mutate` to
sample the implementation and `./patch/check.sh bench` for the paired
comparison with shipping Rust and Rust over the same K dependencies.

| K file | Operations and owned decisions |
| --- | --- |
| rules | 0 through 6 select the solver, test column and item bookmarks, preserve runs, record observations, check translated overflow and choose reuse, lookup or solve |
| minimum | 7 and 8 compute automatic minima and drive recursive min-content measurement |
| header | 9 through 11 compute root metrics, compare identities and epochs, select dirty children and decide rollback |
| line | 12 owns constraint spaces, eligibility, geometry and transfer of one result |
| column | 12 walks the changed span, validates adjacent margins and shifts clean children |
| row | 12 finds the line, measures natural sizes, stretches changed and clean siblings and computes baselines |
| transaction | 12 drives the cache protocol, disposes of unused loans, charges and authorizes publication |

## Calling convention

The header consumes the 100 geometry words, 38 identity and constraint
words and the Calc table. Pass a zeroed 21-word state to `fx_p_head`.
While it asks for a child, call `fx_p_clean` on both keys, the old
and new epoch halves and the patched flag. Feed its result back. A
transient decline marks the budget. Any decline rolls observations
back to the caller's mark. Accepted requests name the changed indices.

For `fx_p_step`, lend 32 parent words, a 140-word projection of
each child in order and the Calc table. Each row has the geometry
style, admission fields, flex basis, previous space, size, offsets
and baselines. The caller lends 576 zeroed state words once per
transaction and a 16-word service reply. It returns on each request
and re-enters with the same state. No pointer survives a call.

| Command | Adapter action |
| --- | --- |
| 0 | Decline after all retained ids have been released |
| 1 | Apply the requested suffix shift, charge and publish the list |
| 2 | Ask for the child's minimum width |
| 3 or 4 | Query the cold cache or solve the requested child |
| 5 | Release the designated loan |
| 6 | Record if requested, replace and release |
| 7 | Move an existing child |
| 9 | Continue without an external operation |

Slot zero holds the edited child. Slots 1 through 32 hold natural
or stretched results relative to the line start. The API owns opaque
fragment ids and persistent child lists. Rust stores the ids at the
indices K assigns and asserts an empty table on either exit. Existing
sibling spaces preserve opaque layout fields when K changes their
cross dimension. The K state contains scalar views of live loans
and carries each child run as two words.

## Evidence

The Rust observer captures minimum queries, full request space words,
cache hits and misses, solves, observation eligibility and serial,
placements, releases, suffix shifts, final geometry and charge. Cases
cover cancellation with outstanding loans and either side of the
dirty span, budget and line length limits. The 8,192-word limit is on
the test record only. A K transaction accepts the actual number of
children. The production limit on a wrapped line is 32, and columns
accept four changes within eight positions. See [research](research.md)
for the cost of projecting the whole list.

The final stream has 14,960 distinct calls, including 1,506 line
transactions. The [replay](oracle/replay.lsrk) checks exact event
order. Commands 5 and 6 consume a loan. A replacement in the trace
has a separate release event. This distinguishes returning a retained
list from leaving an extra reference in scratch.

The oracle has 1,679 lines of handwritten probes, drivers and replay
code and 731 lines under oracle/adapter. Counts exclude generated
bindings, the fixture, the shell launcher, mutation tables and
benchmark samples.

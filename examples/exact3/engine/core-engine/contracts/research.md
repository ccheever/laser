# Contract observations

The first portable capture recorded only post and take_revision.
Seven of the 80 cases completed without either call. The extra
observations capture constructor masks, open actions and terminal
effects. For example, the root font key can pin the current size
without requesting a revision. The effect check distinguishes a
font change from an unchanged preference with no write or command.
Every case now contributes a nonempty trace. The helper probes
exercise the two shared test modules without claiming engine's
failure_tests.rs.

The dispatch tape retains the exact order of calls through a
per-test dictionary and an index for each invocation. The request
tape records the preceding dispatch count, tag, numeric fields and
URL or chord. The terminal predicate consumes post-delivery facts.
Rust still interprets the chord. The replay compares values at the
covered interfaces. Original test assertions in the adapted runs
also observe the surrounding Rust providers.

The portable suite and five helper probes pass with the regenerated
fixture. The expanded selection adds five cases and two helper
probes. All seven additions pass. Sixteen cases that pass in portable
mode fail in the expanded build. In each, received unwraps an absent
revision at contract.rs line 62. The harness requires an identical
name, location and panic message for each failure in the reference,
observed and adapted builds. This comparison does not locate the
underlying cause of the missing native revisions.

Of 177 case executions, 158 produced dispatch traces and 175
produced requests. The two sets overlap. There were 919 posts,
2,310 polls, 720 masks, 710 opens and four terminal effect checks.
The five controls invert session presence, bypass the raw clock
query, union permission bits, invert the existing-session choice
and ignore the font change. They failed 150, 119, 171, 160 and
two tests respectively.

An early repeat reused a regenerated test binary after the workspace
was restored. The source copy retained its original modification
time. The runner now updates the scratch source and fixture times
before asking Cargo for the stock diagnostic. This prevents a cached
success from concealing the compile failure.

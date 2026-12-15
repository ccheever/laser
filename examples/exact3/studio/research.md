# Studio port study

## Ownership

[observed] The pin has one library file. The board's design is named by
the session digest. An entry generation also changes on selection and
input without a revision change. A running worker still owns its credit
after a newer generation makes it ineligible to publish. The two private
states in board.lsrk and worker.lsrk retain scalar indices across the
host calls. schedule.lsrk checks the completion before touching a
preview. The test-only seeded faults go through the same transitions.
The launcher, session, compiler and static emitter remain separate crates.

[inferred] A stable ordinal works in place of a completion's name lookup
because declarations are unique, append-only and never reordered. No
consumer is allowed to forge job identities. No deduplication defense
against a malicious channel is claimed. A board can lend at most the
u32 slice length in words. The Rust usize collection model permits
larger arrays on a 64-bit machine. Physical allocation failure, panicking
callbacks and a disconnected worker that never sends Done are untested.

## Dependencies and friction

[observed] The vendored K files come from base snapshot 006, Engine API,
Studio API, Session Host and the shared Contract CLI declaration. The
build uses the host's manifest reader, digest, comparison, UTF-8 writer,
decimal writer and engine verdict and failure declarations. The adapter
speaks typed Studio values so it never needs to parse or emit their JSON.
The API codec has a different private base_string signature. Joining
the reachable definitions avoids changing either snapshot. A direct
record import would still leave private enums and HostWriter, which
has a bool field, outside the supported graph. The generated Rust slot
constants come from the same K declarations used by the state machines.

[observed] The Contract lane still lists forma_params.rs as untouched.
The local studio_contract in dependency.lsrk supplies the publication
decision, including the zero-live and all-refused cases. The driver
invokes the real Contract dependency for compilation, validation, file
installation and rollback. Its callback runs the K edit continuation.
The Contract CLI remains an external dependency.
A launcher query or launch likewise invokes the user's registered Hosts.
K has no open trait callback ABI. These operations require a carrier.
Only the dependency snapshot's reachable definitions enter the generated
unit. No type definition was forked.

[inferred] Keeping the first failure and the slot generation visible
made the retry and cleanup paths straightforward to test. Most adapter
volume comes from the variants Rust requires when lending a typed
record and reconstructing a returned value. The protocol is private
because a bare integer would otherwise authorize an unchecked transition.
A payload-bearing request enum would reduce the number of manually
paired tags and fields. No new language feature is needed for correctness
within the measured interface.

## Evidence design

[observed] The scripted clients compile against both libraries. They
compare complete public results and ordered records, including host
closure. The sample contains the test scenarios and mock, bounded
selections, declaration failures, edit failures, malformed host replies,
fixture exhaustion, and a deterministic sequence from seed 0xe323.
Each scripted ABI observation is retained only after comparing the
client outputs. The portable replay checks every word before and after
one transition. Its private intermediate states are observations of K.
The independent Rust oracle is the public result and effect sequence.
A K trace alone could preserve an incorrect private representation.

The original board tests also run through a forwarding observer over
both builds. The runner compares the synchronous answers including
ordered cards and error text. A tick can see a different completion
order on the same host. Reads can show different intermediate refresh
states. The original tests validate those races and the K suite replays
the actual observed completions. The static-web tests are registered
by studio/server. They do not call Studio. A separate copy of the
fixture expressions records anchor matches, refusal terms, normalized
source comparisons and size checks. The emitter, Brotli and the test
fixtures remain Rust or Bun. None counts as library work.

## Negative controls

[observed] The first kmutate sweep used seed 1 and a limit of 12
faults per file. All 10 candidates on select and all 5 on dependency
were sampled. The other four files are samples. Of 63 faults, the
first offline script replay rejected 62. Disabling the test-only
EagerDeclare branch survived because none of the public clients can
set Fault. A new private continuation at declaration step 13 now
requires the early launch and propagates launch refusal. It rejected
that mutant at test 112. The private checks also cover the other four
fault settings. This sampling leaves many individual edits untried.

[observed] The original web test with desktop Chrome timed out on
Target.createBrowserContext at the first launch by hand. Eight other
Rust tests passed. The launcher now looks for the installed Chromium
headless shell in the Playwright cache before falling back to desktop
Chrome on macOS. CHROME overrides discovery. The timeout stays at 15 s.

[observed] The installed Chromium shell passed the isolated web test
and the next full stock run's web case. That run failed six engine
launches before reaching the board. A session first binds an additional
socket whose name includes the PID and a nanosecond timestamp. Its
88-byte prefix grew to 104 bytes with a five-digit PID, one byte too
long on Darwin. The runner uses a short test scratch root to leave
space for the suffix. All eight non-web cases passed on this path
against both the original and the replacement. A later stock invocation
again hit the browser timeout. The measurements include machine load.

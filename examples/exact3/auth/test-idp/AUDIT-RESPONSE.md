# Provider audit response

## Round 3 (audit of 3b5476346), compilers 9d7587d8 and 91ed8193

Each finding is now an input the unmodified Rust answers in the
generated vectors. The replay failures seen before a K change are named
under each finding; for A5 the -2 refusal is the auditor's observation,
and the arena change was made before its traces were generated.

### A3 — `..` after a drive-letter segment

The url crate never removes the slash that follows a two-byte segment
`X:` or `X|` (`last_slash_can_be_removed`), at any depth and for every
scheme, so `..` after it leaves the path as it is. The earlier K only
kept a drive segment at the root. `id_path` now applies the url rule
to the segment before every `..`. Traces 46 to 48 and 54 to 57 carry
`http://127.0.0.1/C:/..`, `C|/..`, `C:/a/../..`, `notes://h/a/C:/..`,
`notes:/C:/..`, `notes://h/C:/../cb` and the non-letter control
`notes://h/2:/..`. Trace 54 failed until the rule covered every depth.
The million-input differential composes drive segments (`C:`, `D|`,
`c:`, `1:`) with dot segments, and the socket comparison sends the
auditor's three URIs to the unmodified Rust binary and to the K binary.

### A4 — empty userinfo

url refuses an empty userinfo only when a path or query follows the
`@` directly (`notes://@/cb`, `notes://@?q`); `notes://@`,
`notes://:@`, `notes://:@/cb` and `notes://:@?q` are accepted with an
empty authority. The K rule is that same condition. Traces 49 to 53
carry the six spellings; trace 52 (`notes://@`) failed against the
previous session's draft rule.

### A5 — direct targets above 16384 bytes

K no longer bounds a target or form by the wire limit. The decoded
field buffer, the field index, the reserved-name scan and the host
decode are arenas sized by the input (`id_parsed`, `id_fields`,
`id_reserved`, `id_http_host`). A failed allocation returns -5, which
the adapter turns into Rust's allocation-failure abort. The only
remaining bound is a target of 1,431,655,765 bytes, where three bytes
per input byte would no longer fit a u32 index. Traces 58 and 59 send
a 16,446-byte and a 30,203-byte target, each with and without an
account, so both the redirect and the account chooser are answered.
test_id_redirect_maximum checks 16384, 16385 and 20000-byte URIs, and
the differential sends a 17,000-byte redirect URI every 4000 inputs.

### A6 — Content-Length bound

test_id_read_length_bound accepts `Content-Length: 16384` with its
span and refuses 16385. The seed `num[0]>16384` to `>16385` is a fixed
row of oracle/mutations.tsv and is refused in every check.

### Generated inputs (R11)

`oracle/compare.rs` runs inside `./check.sh` against the unmodified
crate: 1,100,000 authorize requests through `Provider::respond` and
`id_respond` (status and whole body compared), 1,100,000 generated
HTTP heads through the original `wire::read_request` over a byte
cursor and `id_read` (acceptance and every span compared), and
1,100,000 argument lists through the original CLI parser and `id_arg`
with `id_diagnostic` (result or error text compared). It panics on the
first difference and prints it.

### Sockets and bypasses (R9)

`oracle/adapter/client.py` starts the unmodified Rust `exact-auth-idp`
and the K-backed one and sends the same seven authorize requests over
TCP, A3 and A4 included; the replies must be equal. The check then
builds a copy of the adapter where `id_arg`, `id_read`, `id_respond`
or `id_write` can each be skipped, and requires the same client to
fail for each one. This stage now runs before the dependent OAuth suite.
It used to run after it, so the OAuth timing failures on this host had
kept it from running at all.

### Mutations

kmutate seed 17, 150 faults per file, on redirect, fields, wire and
protocol: 8, 6, 9 and 10 survivors on the first run. Each one got a
test or a line in mutation-survivors.tsv. The same seed was rerun
after the new tests and drew a partly different sample. That rerun
left 7, 5, 3 and 2. oracle/kmutate.tsv holds the union of both
samples with both results. The first redirect run overlapped edits
to the test files, so its refusals at lines 257 and 285 cannot be
trusted. The rerun found both surviving, and both now fail replay
(traces 68 and 69 and test_id_redirect_survivors). The other five
files (bytes, challenge, cli, service, store) were sampled once with
the same seed. That run found the CLI fault bits unpinned in replay.
The full differential compares them but kmutate runs only replay.
It also found the configuration bound and held-row ordering in the
store unpinned. test_id_arg_fault_bits, test_id_register_bounds and
test_id_held_order now refuse those mutants (checked by hand).

Totals over the nine files: 1,229 distinct mutants. 43 survived
their last kmutate run and 10 of those were refused by hand after the
new tests. The remaining 33 are in mutation-survivors.tsv. They are
equivalent, need a failed allocation or need an input above
1,431,655,765 bytes.

- redirect: test_id_redirect_survivors refuses a bad second hex digit
  in a host escape and a leading single colon in an IPv6 literal. It
  accepts a `::` gap after the first word and keeps a quote unescaped
  in the query of a non-special scheme. The rerun added an invalid
  scheme character in a configured scheme (`no_tes`) and a user name
  or password on `notes`. Rust refuses them in traces 68 and 69 and
  accepts `notes://:@h/cb` and a configured `a-b.c+d` scheme. Traces 60 to 65 send the
  same inputs to Rust. Four survivors are equivalent or need a failed
  allocation (lines 72, 90, 269, 303).
- fields: test_id_field_empties and trace 66 cover runs of empty
  `&` pairs. The rest are equivalent or allocation-only.
- wire: test_id_headers_cut cuts a head at each boundary of the
  request line. Two Rust-backed wire cases start with a bare LF and
  with LF CR LF. The `end-p<10` and `i<3` survivors are equivalent.
- protocol: a status whose fourth byte is 0x80 is now refused as
  Rust's slice panic (test_id_status_precedence). test_id_space_formula
  pins the three loan sizes. test_id_respond_highwater keeps m[17]
  after a shorter request. test_id_respond_scan puts a live row ahead
  of an expired one and requires bit 12 to scan past it.
  test_id_respond_short_header refuses a 19-word header and a 4-byte
  configuration. Trace 67 sends POST to another path and GET and PUT to
  /oauth/token. Rust answers every one of them. Mutating each guard by
  hand now fails replay. The id_span pair of the length guard and the
  two allocation checks remain in mutation-survivors.tsv.

The fixed seed `n<8:` matched a line of the refreshed base `pull.lsrk`
and stopped the check. It is now anchored as `p<end and n<8:`.

### Results on 3214567e

The last full check ran on 2026-12-15 under compiler 3214567e with
base snapshot 007 (evidence.json) and exited 0:

- 173 K tests (118 Rust vectors covering 403 provider requests, and 55
  private) in native-o3, native-asan-ubsan and pilot, and 173 in
  wasm32. Lean approved 1,230 sites and kept 997 checks. All 17 fixed
  mutations are refused.
- Generated inputs: 1,100,000 provider requests (307,893 redirects),
  1,100,000 HTTP heads (239,892 parsed) and 1,100,000 argument lists,
  with no difference from the unmodified crate.
- 6 CLI cases and 7 socket cases match the unmodified binary. Skipping
  id_arg, id_read, id_respond or id_write makes the client fail each
  time. exact-auth-test-idp passes 15 of 15.
- exact-auth-oauth passes 109 of 109: lib 17, refresh.rs 12 and
  session.rs 80.

Two earlier full runs on the same K exited 1 in session.rs. One passed
105 of 109 OAuth tests. In the other, under 3214567e, 47 of 49 session
tests passed and `seeded_expiry_during_staging_preserves_the_committed_records`
deadlocked. I stopped that test process after 15 minutes without CPU
time. The rest of this section explains those failures. They
are kept for the audit.

Why session.rs fails here. These tests wait at most 8 s on channels
and leases while the file store calls fsync on the credential
directory and its ancestors. On this shared host fsync took seconds to
minutes: backtraces show the test thread in `File::sync_all` from
`exact_secrets::file::sync_ancestry` and in `jbd2_log_wait_commit`,
with the K-backed IdP thread idle in `accept`. When the wait times
out, the panic unwinds into `thread::scope`, which then joins a helper
blocked on a zero-capacity `send` whose receiver is still alive. The
hang is that join. The failing sections use a fixed JSON transport or
the file lease only, not the IdP.

The comparison (oracle/oauth-io-pairs.tsv) alternates the unmodified
Rust session binary, built from the reference tree with the same
toolchain, with the K-linked one, test by test:

| Test | Unmodified Rust | K-linked |
| --- | --- | --- |
| seeded_early_lease_drop_allows_a_second_callback_to_commit | 0 of 3 pass (3 fail) | 0 of 3 pass (1 fail, 2 timeouts) |
| seeded_expiry_during_staging_preserves_the_committed_records | 0 of 3 pass (1 fail, 2 timeouts) | 0 of 3 pass (3 timeouts) |
| busy_callback_reuses_the_exchanged_payload_and_expiry | 0 of 2 pass | 1 of 2 pass |
| exchange_expiry_runs_while_callback_waits_for_the_file_lease | 0 of 2 pass | 1 of 2 pass |
| file_lease::another_thread_acquires_the_lease_only_after_the_first_handle_releases_it | 1 of 2 pass | 1 of 2 pass |

Both sides panic at the same timed waits (regressions.rs 228 to 231,
382, 543, 770, 832 and 1097, and session.rs 795). Every K-linked
binary was built from the same K source and adapter. The last row
used the 3214567e build, and the earlier rows used builds from earlier
in the day. Side U is the unmodified Rust. The K-linked session binary
from the 3214567e build then ran every test except the first two:
77 of 78 passed, and the one failure is the file_lease test above
(oracle/oauth-session-rest.log). An earlier full run on the same K
passed 105 of 109 OAuth tests, and its 4 failures are the first four
rows of the table. The previous audit host passed all 109, as did
the final run here once the disk load eased (the OAuth lib tests took
15 s against 992 s in the failing run). I did not change or skip any
test. The check now runs the bypass stage before the dependent suite,
and it records the dependent's counts and failing names if it fails.

The paired bench on 3214567e (oracle/bench.csv): 20,000 PKCE challenges
take a median of 2.04 ms in Rust (2.02 to 5.05) and 10.96 ms in K
(8.64 to 13.77). K won 0 of 8 pairs and the median ratio is 4.92.
Peak RSS of the paired child was 32,992 KiB including launch overhead.


## I1 — Parsed host and raw prefix

The unmodified Rust provider returned 302 for
`http://127.0.0.1./cb`. The previous K replay failed case 61.
It also disagreed on escaped dots, Unicode dot variants and an
ignored suffix. The generator now combines 19 host spellings with
six paths, queries and port boundaries. It compares the entire
Location value including the normalized authority, and compares
the final journal in every trace.

id_http_host checks the raw origin prefix against the allowed host,
then checks that the suffix leaves the normalized host unchanged.
One final dot is valid on the IPv4 literal. A second dot, a trailing
dot on localhost, alternative IPv4 spellings and expanded IPv6
loopback spellings fail. The implementation handles percent decoding
and ignored scalars in the suffix. A separate development probe
swept the non-ASCII scalar range as a suffix of the IPv4 literal
with the pinned Rust URL parser. The replay checks both endpoints
and neighbors of the ignored ranges. This comparison is scoped to
the provider's three HTTP origins and configured callback schemes.

## I2 — Exact expiry

test_id_expiry_edges calls both grant lookups at ticks 9, 10 and 11
for a deadline of 10. It bypasses pruning so that an expired entry
can still be present, as after a bounded maintenance pass. A bad
verifier spends a live code while an expired code is left untouched.
The access check inspects the response status. These observations
separate both comparisons from the pruning rule.

## I3 — Query, authority and long durations

Trace 23 includes the one-character query and `notes://lo gin/cb`.
Traces 43 through 45 obtain codes and redeem them with lifetimes of
18,446,744,073, 18,446,744,074 and 2^62 seconds. test_id_long_lifetime
checks the stored nanosecond deadline below and above the conversion
limit. This catches changes in either direction even when the HTTP
response is unchanged.

## I4 — Refresh ordering

test_id_refresh_sort checks that a timed grant goes before a refresh
row and that a second refresh does not. The test calls id_earlier
directly because id_insert skips the sorting pass for refresh rows.

## I5 — Host clock overflow

A Rust probe adding 2^63 seconds to Instant::now() panicked with
`overflow when adding duration to instant`. test_id_clock_overflow
failed against the old saturating code. The host supplies the result
of the platform clock's checked addition. K checks it after grant
and fault handling, returns -4 on an unrepresentable access deadline
and the adapter restores the panic. The expired-token override still
sets the lifetime to zero. A representable deadline beyond the u64
nanosecond observation window stays live up to that window's limit.
The equality change in id_until is equivalent because adding the
remaining distance already yields u64::MAX.

## Host ownership

The lib.rs row is partial at rung 3. Rust owns the listener, accept
loop, stream operations, threads, mutexes, condition variable, waits,
wakes, joining, clock and entropy. K owns provider state, service
phases and the hold epoch. The protocol row retains its integrated
claim after the redirect correction. Original tests remain replayed.

## Reapplying the audit changes

Both deadline mutations failed case 123. The refresh comparison
failed case 126. Both query and space mutations failed case 61.
Raising the seconds threshold by one trapped on multiplication
overflow. Lowering it by one failed the stored deadline comparison
in case 127. The latter change was previously thought equivalent.

## HTTP parser follow-up

The wire sample accepted ten changes. test_id_read_header_edges
distinguishes nine of them on individual replay, including an invalid
UTF-8 byte, incomplete start lines, a bad leading CR, LF-only headers,
a truncated terminator and a complete buffer with a shorter end bound.
Two changes read past the loan and trap. Restarting the delimiter scan
from byte 3 costs more on a growing prefix but returns the same result.
The equivalence table records the cursor invariant.

The fields sample forced the invalid-scalar branch to false at line
24. The decoder then treats an error length as an absolute byte index
and stops making progress on malformed UTF-8. The replay exceeded
70 seconds. This is recorded separately from ordinary rejections.

## New mutation sample

The [second sample](oracle/kmutate.tsv) used seed 17 on all nine
implementation files. It rejected 330 changes initially. Of 29
survivors, 21 failed individual replay with added tests and eight
preserve behavior as described in [the table](mutation-survivors.tsv).
The separate timeout is described above. Additional tests exercise
the ordering of different grant types at one deadline, mixed-case
configured schemes, the maximum callback size and punctuation,
short saved records and pruning before log reads. When the same
operator appeared twice on a line, each occurrence was replayed
separately. On the port check only the first comparison is redundant.
On the status check only the second comparison is redundant.

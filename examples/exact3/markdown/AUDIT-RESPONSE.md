# Response to the independent Markdown audit

The first review refuted the earlier parity claim. The original 84,872
requests missed interactions among syntax rules. I added the review
examples to [audit_cases.rs](oracle/audit_cases.rs) before changing the
parser (commit c306ab899). The native comparison reported 47 differences
in the then 785 additional requests, including a trap. After the K changes
the same 785 matched. These cases remain in the ongoing check.

## Public results

Unless specified, each document in the first loop of audit_cases.rs checks
style, plain text, both segmentation functions, pieces and selection.
The expected values come from the pinned Rust library.

| Finding | K change | Regression input or check |
|---|---|---|
| A | The span reader checks the logical start of a continuation before stripping paired spaces. | Double ticks enclosing spaces around LF, plus a closing tick after a quote prefix |
| B | A bare video URL can include parentheses. Only a bracketed link requires the destination terminator. | YouTube URLs ending in either parenthesis, including the full href |
| B2 | The bare figure path retains reference positions while suppressing inline replacements in the displayed URL. | Both supplied URLs ending in a bracketed reference, including the shorts link |
| C | Plain text hides a fence's following LF or CRLF. A final CR remains visible. Block iteration still advances over it. | Backtick and tilde openers followed by a lone CR |
| D | Compare the original heading level for toggling. Clamp only when writing hashes. | Direct edit at levels 0, 1, 6, 7 and 255 |
| E | Wire editing uses selection availability, including an empty set of sampled content. | Bold on range 2..3 of the three backticks |
| F, I | Destination whitespace crosses a logical line using the content index, skipping quote prefixes and Unicode indentation. Source positions stay in the original string. | Valid and invalid continuations with a quote, title, list indent or nonbreaking space |
| G | The destination index skips an escaped parenthesis even with an open code span. | Empty label followed by an open parenthesis, tick, escaped close and tick |
| J | Compute the right trim inside the remaining info range after consuming mixed markers. | Open and closed mixed fences, including a trailing space and no language |
| K | The JSON reader accepts a leading plus in the four hex positions, as Rust's unsigned radix conversion does. | Signed escapes in face labels, kind names and prefixes |

[generated.rs](oracle/generated.rs) composes prefixes, delimiters, URLs,
fences, joins, titles, Unicode, selections and commands using seed 20261215.
It also varies JSON escapes. The gate compares 198,656 calls from 65,536
generated documents on optimized native, forced-check ASan/UBSan and
Wasm32. A 48-document sample goes through Pilot too. Repetitions count.
This is an independent sample, smaller than the reviewer's search.

## L. Large requests

The old 512-byte multiplier failed on the 8,506,923-byte probe with
`Markdown workspace exceeds u32: TryFromIntError(PosOverflow)`.
The adapter now uses 4 times (4096 + 96 times source bytes + 64 times
auxiliary bytes), calculated in u64. It retries on K status 1 up to the
largest aligned slice. An overlong reply takes the 12-byte rejection path.
[refusals.rs](oracle/refusals.rs) checks the arithmetic on both sides of
the limits. [stress.rs](oracle/stress.rs) compares actual style at
8,506,923 bytes and segments at 9,000,000 bytes through the runtime adapter.

The region still uses a u32 byte length. With empty auxiliary inputs the
initial region fits through 11,184,767 source bytes. Expansion can exhaust
space sooner. A request outside this ABI can still panic in the adapter.
The large probes use plain ASCII and do not demonstrate arbitrary document
sizes or memory parity.

## M. Reproducibility and ownership

The old evidence used an earlier compiler and omitted the Rust version.
The gate records both pins, the executable and joined source hashes, host,
rustc version, commands, exits and counts in its output directory. The
build-only command writes a separate build.json. Both Cargo artifacts
are selected from Cargo's JSON output. All Unicode transitions are checked
against the pinned Rust toolchain. The K table ships in the checkout.

The adapter transports absent ranges explicitly, checks the order and
uniqueness of K's face rows before materializing the Rust map and retains
K's runtime provider strings for the required static lifetime. The test
overlay keeps public type declarations and test bodies. Both the crate
and dependent have to dispatch a real request. Rust retains allocation
of the caller buffer, ABI conversion and the Rust-facing result types.

## N. Accepted mutations

The 12 non-equivalent edits accepted in the review now run in
[recheck.py](oracle/recheck.py) against the stored vectors and private
tests. The original 52 hand-seeded checks remain separate. A successful
mutant build followed by a failed case, guard or runtime trap demonstrates
a rejection. A build failure alone does not count.

| Review edits | Checks |
|---|---|
| m04, m05, m06 | 254 to 256 quote markers, nine and ten digits, 508 to 512 spaces in two-space steps |
| m07, m18, m22 | Single and nested parenthesized titles, three and four leading spaces, task marker followed by space, end or a letter |
| m14, m20 | Maximum u64 label and adjacent values including overflow, plus 31 to 33 reply runs |
| m01, m02, m11 | Private strict mail and scheme parsing at each length and a trailing hyphen |
| m16 | Exact and one-byte-short work regions for a single source byte |
| m08 | Equivalent under both flanking conditions. See [the proof](mutation-survivors.tsv). |

The audit inputs and [additional boundaries](oracle/boundaries.rs) use
the stock Rust crate. [Private tests](oracle/guards.lsrk) also isolate
conditions such as dirty storage past field ends, reference hash wrap,
marker length, piece merging and URL parsing where a public result might
mask an internal difference.

## O. Worst observed performance

The worst elapsed time in my paired probe came from nesting emphasis,
repeating `*a ` and then `b* ` each floor(n/6) times. Matching delimiters
and styling overlapping ranges still gives quadratic growth. The runs
agreed on output. These are individual optimized calls on a shared host.

| Bytes | Rust style, µs | K style, µs |
|---:|---:|---:|
| 996 | 106 | 285 |
| 9,996 | 8,962 | 20,896 |
| 99,996 | 371,932 | 2,965,068 |

The largest ratio at about 100 KB in this probe was prose segmentation,
6,821 µs versus 12 µs (about 568 times). A line of pipes took 2,938 µs
versus 8 µs. Very short Rust calls make these ratios noisy. The review's
wider search saw about 3,400 times. K initializes per-byte columns even
on simple segment calls. These results do not establish a speedup.
Run the stress executable in the check output with argument `time` to
repeat the paired probe. Setting MD_PROFILE=time includes it in the check.

## Scope of the mutation search

I ran kmutate on a frozen pre-fix copy from 8dbc68deb, with the joined
Wasm build, committed corpus and private guards in each disposable copy.
The [per-file counts](oracle/mutation-counts.tsv) cover all 20 local
implementation files plus vendor/base/text.lsrk. The default sample was
40 per file where available. Offsets supplied one candidate and the
Unicode data supplied none. Of 761 seeded faults, 688 failed immediately
and 73 passed. There were no timeouts. I mapped each accepted location
to the corrected source. The [replay list](oracle/mutation-tests.tsv)
has 54 of these faults and 12 from the reviewer. The equivalence ledger
accounts for the other 19 and m08. Sampling leaves untested fault sites.

## Additional checks from the updated Rust guidance

The full check also runs [a million-input comparison](oracle/million.rs)
against optimized stock Rust and the adapter over native K. Each iteration
exercises the typed operations, including edit application, atom fields,
provider names and wire projections, plus raw video and request handling.
It compares raw bytes with Rust UTF-8 admission, tests unsupported tags
and prints the failing input, range, argument seed and configuration on
a difference. Four deterministic streams share the grammar with the
smaller cross-target run. A million calls per entry includes repetitions,
particularly on small argument domains. It does not reproduce the
independent reviewer's exact sample.

[The bypass check](oracle/bypass.py) runs five comparisons against stock,
then repeats with each adapter binding returning zero before calling K.
Every comparison must fail in the second run. The integrated test list
is compared with the stock list on the host including the ignored case.
The overlay uses no serde decoder or encoder.

## Clean rerun

On December 15 I extracted `git archive a70d1d60428f021937e227de670ecba04ec95027`
and used new build and Laser cache directories on macOS arm64. The full
`./check.sh` passed in 20 min 17 s. With RUST_TREE unset, `./check.sh build`
then verified and built the same joined K source. SHA-256 snapshots of
the archived crate agreed before and after. Both runs used an identical
copy of compiler 2f0700f0. Linux was not exercised here. The committed
[evidence](evidence.json) comes from the full check.

* Both native arms and Wasm matched 84,872 original, 1,016 additional
  and 198,656 generated requests. All 190 local function entries ran.
* All 2,215 original-stream Pilot batches passed, with 3,596 smaller
  companions. So did 74 additional batches and 41 private tests.
* All 52 original edits and all 66 regression edits were rejected.
  Fresh Rust output matched all 72,495 stored vectors.
* The adapter passed 20 unit tests, 69 integration tests, one doctest,
  three adapter checks and three llp-terminal tests. Both runtime probes
  observed request 5. Both large requests matched.
* The million-input run matched all typed entries and the raw byte probes.
  All five adapter bypasses were rejected.

The seven temporarily partial source rows are restored at rung 3.
Independent confirmation is pending.

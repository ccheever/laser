# OAuth independent audit response

The audit of `3b5476346` found six missing fast checks and no observed
incorrect K answer. The 4 GiB case was inferred. This response separates
the observed results from the limits that still apply. The original response used
compiler update 4. The current evidence uses update 7. See [evidence.json](evidence.json) for the executable
digest, compiler and Rust pins, commands, actual counts and case names.

## F3 · Full check in a Git checkout

Fixed first in `a5862b961`. The check had compared the installed compiler
pin with the checkout's compiler source directories. The integrated branch
can legitimately contain newer sources. The gate now checks consistency
of the supplied compiler pins and hashes the executable that runs. It
uses the same path in a checkout and a source export. Rust comes from
RUST_TREE or EXACT3_BASE. The full run was launched from the lane's
Git checkout. The independent export check removes both Rust variables.

## F1 and F2 · Fast replay

[The new oracle](oracle/audit.rs) runs unmodified Rust on 17 cases and
regenerates [the committed answers](oracle/audit.lsrk). The direct tests
are in [boundaries.lsrk](oracle/boundaries.lsrk). Rows 21 through 26 of
[mutations.tsv](oracle/mutations.tsv) reproduce the following changes.
A nonzero compiler exit alone cannot pass the control. Each mutated
test run must report at least one failed assertion.

| Audit tag | Protected behavior | Fast tests |
|---|---|---|
| c02 | Precise nanoseconds through 4,294,967,295 are accepted. The two larger neighbors are refused. | record_audit_0 through 3 |
| c03 | The valid cleanup mask 3 is distinct from the failure sentinel 4. | record_audit_4 through 10 and record_cleanup_sentinel |
| c07 | A ready login requires a refresh grant before it can be detached. | refresh_audit_false and refresh_audit_true |
| a06 | A token reply requires token_type. | wire_audit_0, 1 and 3 |
| a08 | A subject must be a string. Explicit null fails. | wire_audit_0 and 2 |
| c04 | At steps 83 and 84 the next reads are the inactive access and refresh slots in that order. | install_inactive_pair |

For c03 the outer JSON visitor can reject malformed input again. The
field test calls the same helper as the record reader and checks the
mask and refusal before that second check. The installation test inspects
the emitted action, next program counter and both derived names.

## F4 · Rust replacements in the bridge

The unmodified upstream cases alone still miss a callback parser changed
to split and lowercase. [The public probe](oracle/detached.rs) compares
accepted mixed-case schemes, a banned scheme, a missing colon, an encoded
reserved key and a duplicate decoded key. Both the reference and overlay
run it. [The scratch instrumentation](oracle/bypass.py) substitutes that
simplified Rust parser and independently replaces refusal classification
with TokenHttp. The paired tests are public_probe and
only_invalid_grant_signs_out_and_any_other_refusal_keeps_the_token.
Each must pass normally and fail with its substitution enabled. Separate
controls skip each generated binding used by the production adapter.

## F5 · Dynamic byte comparisons

The query-window and slot-window checks cover the seven sites
across browser, config, frame and transport. They include same-length
mismatches and equal values. The added slot_matched_tag case places
each valid digest at a nonzero offset, then corrupts its last byte.
The native, sanitized, Pilot and Wasm runs use the same committed tests.

## F6 · Configuration lengths

K now plans buffer sizes in u64 before allocation and narrowing. The
adapter handles ABI errors, reserves fallibly and validates client IDs
and scopes in UTF-8 chunks. A blank client prefix may be followed by
text. Whitespace in a scope remains invalid across chunk boundaries.
The public reference probe crosses 64 KiB with multi-byte characters.
Tests config_slice_limits and config_pieces exercise exact fit, one
byte over, 2^32 and u64::MAX without allocating a giant String.

**Remaining limit.** A URL can require more scratch than fits in a K
slice. Valid configurations may also exceed the controller byte bank.
The adapter refuses the URL or returns Storage on construction in those
cases. Full Rust parity for such inputs is unverified. The two affected
source rows are partial in [coverage.csv](coverage.csv). See the
[slice reproducer](repro/slice_capacity.lsrk) and [BLOCKERS.md](BLOCKERS.md).

## F7 · Vendor provenance

[The manifest](oracle/vendor.json) records all 17 origins and hashes.
The source of vendor/secrets/text.lsrk is
`secrets/vendor/grants/text.lsrk`. All nine base files match snapshot
007 byte for byte. The build checks them against the newest published
snapshot when present, checks the pinned hashes in standalone exports
and reports each origin. The standalone negative control edits one copy
of base text in scratch and requires a refusal.

## Remaining platform cases

All four partial test files depend on a file-store capability absent
on Apple. The pinned public constructor returns Unavailable here. The
gate runs [the host probe](repro/file_store.rs), records the 24 case
names and source spans and requires their execution on Linux. The
unmodified tests retain their upstream platform conditions. The memory
journal exercises controller behavior without reproducing the host's
filesystem, process locking, staging or umask semantics.

## Mutation results beyond the sampled audit

The [11 update 4 sweep reports](oracle/sweeps) contain 440 seeded changes.
The focused runs reported 366 refusals. One of those changes removed
the invalid UTF-8 branch at config.lsrk line 109. It made the decoder
loop without advancing. I stopped the two looping native processes by
PID. The tool classified the run as refused. The cause was nontermination.

The 74 initially surviving rows corresponded to 77 distinct edits after
expanding repeated operators on a single line. The follow-up reports show
69 test failures. Eight changes were equivalent in that run. Every initial survivor has a matching replay row. The replays
use full controller traces for session, flow, refresh and install.
[Additional tests](oracle/sweep_cases.lsrk) cover refresh flight names,
digest lengths, scalar fields during compaction, positional record tails,
authority characters, query separators, default ports and diagnostics.
The reference probe separately checks both positional record endings.

## Update 7 follow-up

The two new K modules received 40 mutations each. Of 80 edits,
75 were refused on the first pass. Three more failed the new tests.
[The two remaining edits](mutation-survivors.tsv) have the same output
at equality. The earlier files and their mutation results are unchanged.
Five more explicit seeds exercise input loans, form chunks, exact-fit
publication, form-row scratch and IPv6 validation.

The new scope grammar checks unmodified Rust's public result and error
text. Callback and endpoint comparisons also use the exact validation
space requested by K. The Rust diagnostic cache and scope length framing
are gone. The remaining URL and controller limits in F6 still apply.

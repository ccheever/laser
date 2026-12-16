# Apple inputs audit response

The audit covered revision aa4e82d684. The three complete source rows
are entries.rs, worker_commands.rs and worker_haptics.rs. The reviewer
reproduced rung 2 and inspected rung 3. The eight independent changes
were all refused. No additional row qualifies on that basis.

## F1 · Reproducible build

The clean build failed at the arrival.lsrk byte comparison. I refreshed
engine/api/arrival.lsrk and types.lsrk and added the API's clock.lsrk.
The fixture join takes ea_reading from that source. Without it the new
arrival code failed with LSR0102. The audited commit does contain
examples/exact3/scene/types.lsrk. Its Git blob and the vendor copy
are both e11a87e0712e271a23408448f5805b12da8cb234. The check still
compares all vendor files byte for byte, including scene and base.
Run `env -u RUST_TREE ./check.sh build` in the repository checkout.

## F2 · Signed-zero clock ties

With last = -0, raw = +0 and no origin, the x86-64 regression failed
on optimized native, sanitizer and Pilot before the change. The wrapper
passes Rust's target architecture. K selects the second operand on
x86-64 and the bitwise intersection of the zero signs on AArch64.
The private K regression covers both. The native tables check compares
the actual SharedClock on 2,662 samples and exercises both rules on
every zero tie in that grid. An optimized Rust probe independently
records all four signed-zero operand pairs. Only NaNs compare by class.
The rerun host is arm64 macOS. The x86-64 expectation comes from the
auditor's pinned Rust observation, with no local x86-64 Rust execution.

## F3 · Whole needle

The join audit requires the complete byte literal and closing parenthesis.
Only the exact equal-length guard from session policy permits a variable
needle. Five negative controls include an unguarded bundle and a literal
with a trailing expression. The companion tests exercise empty, equal,
unequal, shorter and longer inputs to apple_session_settings.

## F4 · Reproducible mutations

The compiler pin is part of the digest and must match laser --version
and the report. The audited mutations.json actually contains 19 keys,
18 on 335a4d45 and one on 3214567e. The inventory enumerates all local
executable modules. state/rows.lsrk contains record declarations only.
The new runner also hashes the vendored files and test drivers. It uses
two single-job sweeps at most, 40 faults per file, and a development
WebAssembly replay before the release replay. The gate reads every raw
result and requires exact source and equivalence matches.

## F5 · WebAssembly stack

The companion test invokes apple_session_byte with capacities 32, 2047
and 2048, including the first and last bytes and an Exact3 URL. It ran
the unchanged 8 KiB array on release wasm32 under Node and on all three
native test arms. Linux hosts lacking wasm-ld record an explicit omission
after a standalone linker probe. A failed K build still fails the check.

## Runtime dependency

For each complete entry the mixed trace must change when a K answer is
perturbed. Switching that entry to its original Rust body while calling
K and discarding its answer restores the stock trace and therefore fails
the dependency test. Each replacement is compiled separately with every other
adapter still active in that configuration. The earlier bypass, poison
and deliberate leeway failure controls remain active.

## Rerun results

A clean export of 02c2c7abe6 built both libraries with RUST_TREE unset.
The comparison on compiler 3214567e passed 353 main and 56 companion
cases on each of optimized native, sanitizer, Pilot and WebAssembly.
The five invalid needle forms were refused. All 23 Rust substitutions
were detected across the interval, seek and producer builds (8, 9 and 6).
The stock and mixed runs matched 34 inputs and 14 dependent tests.
Each package ignored two. See [evidence](evidence.json) for the commands,
signed-zero probe and counts, and [coverage](coverage.csv) for scope.

After the audit, the reader projection added one executable K module.
All 20 modules have fresh reports on 3214567e with the current vendor
bytes. Of 716 seeded changes, 710 were refused at the fast stage. The
other six passed both stages and match [documented equivalences](mutation-survivors.tsv).
The two debug cursor changes cannot observe zero. The fixture cursor
cannot fail on a validated string with that loan. A different in-range
search pivot preserves the lower bound. The two stamp changes relax
a precondition already enforced by both callers or repeat an identity
copy. The reader replay refused all 27 available changes. A clean
export of 05cb491000 with empty scratch and no Rust tree revalidated
all 20 raw reports and reproduced mutations.json byte for byte.

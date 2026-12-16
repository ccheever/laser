# Geometry replay notes

The original portable target includes eleven tests assigned to viewport.
The geometry collector runs the remaining 68 portable tests. An explicit
EnvViewport call did not dereference the observing wrapper and rustc
reported E0277 at ce_geometry.rs:277. The capture now sends that call
through the wrapper's inherent method, which forwards to the same trait.
The separate original Cargo target keeps the explicit call unchanged.

The first successful capture produced 430 engine observations from 62
of the 68 cases. The roster assertion caught the six tests with no
environment call. Five compile source documents, two of those also
inspect route or plan results, and one calls layout math directly.
A Rust test's presence in a passing Cargo roster does not establish
that any of its inputs reached K.

The owners case issues six compile requests that expect attribute
errors. Its supplementary observation records each original source,
the exact attributes, id, message and StyleId. The tags stream contains
literal strings or opaque expressions. The driver invokes the existing
lowerer operations for owner conflicts and style validation. Source
files under vendor are unchanged. The selector imports only reachable
declarations, expanding tabs in the scratch join to match the lowerer's
two-space indentation. The schema image and byte primitives come from
the other checked-in providers. These tests make no coverage claim on
contract or layout production code.

Two temporary providers serve only the dependency cases in the root
file. The core-layout ledger describes a font evaluator and leaves
general expressions with Rust. env_ops.lsrk accepts postorder scalar
programs up to 64 rows. It retains binary64 values through sums,
products, offsets and segment edges and narrows once at the root.
The observer rejects unrepresented MathOp variants. It includes the
four rectangles and the fold counts even when the expected result
is undefined. No basis-dependent expression is supported.

The placement rule in contract/lower/src/nodes.rs has no equivalent
in this checkout's K lowerer. root.lsrk checks the event name, tag and
first-node condition. Its caller extracts those fields from the three
test inputs and the simple accepted examples. These providers are for
the differential oracle. They can be removed when the actual operations
are available. Neither replaces a whole crate or feeds the Rust
engine's run-time decisions.

The placement sweep refused all 15 seeds. An extra press input first
failed the stock positive assertion with lower-press-not-control. It is
a useful separate error. The fixture now checks that exact rejection
and compares only acceptance by the placement check. The original
three keyboard errors and the valid root main still run.

The first scalar sweep refused 37 seeds. A malformed segment can
select a physically present row outside the declared columns or rows.
An unsupported operation also needs an otherwise valid zero-argument
range to reveal accepting it as a product. Adding those guards refused
both mutations. The final sweep refused 39 of 40. The remaining
non-strict comparison on selector five is equivalent because an
earlier else-if branch already consumed five.

The inspector capture records ten sources and ten encoded plans.
The syntax provider in inspector.lsrk implements only the single
optional each loop, visit key, modal and inspector selection from
contract/syntax/src/inline/routes.rs. No K equivalent of this rewrite
was found in the syntax checkout. The lowerer's cl_routes_settings
turns the selected presentation into the actual wire mode and
inspector request. A shadowing loop with an unbound key reaches
type-unknown-name. An unused inspector attribute instead reaches
lower-unknown-attr. The first mutation sweep highlighted a malformed
empty entry. The provider now rejects an empty entry explicitly.
The replacement sweep rejected 39 of 40 seeds.

The separate plan replay takes the original bytes, admitted masks and
expected result of Plan::decode. It calls the plan owner's plan_decode
and checks the exact table, field and row of every bad reference. The
selector uses the plan group's original order and full source files.
The ten cases include six unedited plans, one duplicate inspector and
three incorrect route references. Accepting equal successive inspector
IDs incorrectly accepts the duplicate and fails that case.

The grouped-only case records eight source documents. It observes
authored padding origins from the actual mapped plan, alongside the
unrelated UA tag rows of the nested row. Like the original assertions,
the replay matches authored padding. It compares all four names and
origins in order. The capture also includes both shorthand refusals
with their complete diagnostic text.

The driver projects the two declarations, both ternary operands,
the list's actual attribute keys and the addition expression. The
grouped lowerer derives default sides using the schema's style IDs.
The class selector resolves both names, then the class pair matcher
chooses row order and removes overrides. The origin reader formats
the resulting name. Only an unshadowed class expression reaches the
lowerer's computed-list check. The first graph encoding gave numbers
payload bytes even though opaque leaves take none. The graph checker
rejected both numeric cases. Using kind zero with no bytes for numbers
and kind one with the exact string payload for strings corrected the
transport. Reversing the own-key check failed all eight vectors.
The group uses unchanged declaration sources from contract/lower.

Geometry's Cargo builds and the public adapter originally shared the
parent's stock target directory. Cargo serializes compilations, but
a later feature build can replace a library at a path a separate
rustc driver has already recorded. The next geometry run will use a
dedicated target under its own work directory. Its two flag sets,
cargo commands, source pin and expected observations stay the same.

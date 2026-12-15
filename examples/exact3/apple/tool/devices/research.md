# Device port observations

The first checkpoint covers interactive launch PID extraction. The
36 Rust answers include both embedded test inputs, last-colon precedence,
reverse fallback, unsigned bounds, whitespace and 16 seeded lines. K
borrows a byte window and uses base 006 for UTF-8, whitespace and decimal
parsing. It allocates one local word for conversion. No host calls.

The rule for the first timing baseline is the median wall time for
360,000 calls, with six alternating process pairs, identical ordered
input and a checked sum. See oracle/baseline.json. Rust took 14.05 ms
and K 40.12 ms. Peak process RSS was 1,982,464 and 1,998,848 bytes
respectively. The native Rust benchmark compiles the exact original
function at -O. K includes the ABI call and text validation. The
measurement includes process noise, lacks a noise control and says
nothing about an integrated simulator launch. Retain shipping Rust.

A first harvest failed with JSONDecodeError on U+0085 because Python
splitlines treated data as a line terminator. Splitting on LF keeps that
case intact. The three native arms and Node's Wasm runtime then agreed.

The second checkpoint uses base 006 pull and unquote. K allocates an
arena for the decoded text and a preorder token arena, resolving the
last duplicate member. The bytes survive until the complete pin result
or diagnostic is copied. Record zero is missing. Rust owns test input
construction. All 80 vectors passed per target and 12 single changes
were refused. The booted override needs a separate private-method test.
The native archive includes the base modules in the Lean counts.

Selection uses a stable index order and caller-borrowed id sets. Every
source candidate retains its input ordinal. The first exact UDID is
resolved before sorting. Ambiguity returns every booted candidate even
if the tie involved a smaller installed subset. The ABI uses JSON only
to marshal Rust rows. K parses raw inventory before any filtering, and
also owns encoding of returned rows. Arena-backed ranges refer to
decoded strings, so escaped spellings compare by value.

The first adapter ran 9 module tests, 25 pool tests and 13 enabled
simulator integration tests. Of the 24 ignored tests in the binary,
several own real devices. The first full library pass had three failures.
Git metadata was absent in scratch, the canvas build saw both original
and copied package paths in one Cargo target, and Swift exceeded its
ceiling by 66 lines. The next pass initializes a private Git repository
and separates the linked target. No source ceiling was changed.

The private-method harness compiles the unchanged booted validator,
event receiver and signed launch parser from the pin in its example.
App event decoding, ordered message precedence and deadline failure
are distinct from the operating system's channel. The press and
qualification helpers are compared using their own test bodies, with
captures at the comparison boundary. These test-only readers cover
the fixture shapes in this pin. They are not general substitutes for
the Notes comparison, diagnostic address normalization or TOML parsing.

With separate targets the nine unit inputs ran again, including the real
stopped child through at_simctl_wait. The unmodified reference alone
also fails ratchets_tests.rs:119, reporting 23,066 Swift lines against
a ceiling of 23,000. The first dependent suite failed the replacement
compile diagnostic at resident_tests.rs:723. Its 25 pool tests passed.

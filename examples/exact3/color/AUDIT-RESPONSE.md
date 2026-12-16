# Color audit response

The [ledger](coverage.csv) records 1,718 complete source lines and 949
replayed test lines at rung 3. The [full run](evidence.json) was
refreshed for compiler Update 7 on macOS arm64. [Research](research.md)
records the current checks and the change in Lean approvals. See the
[interface](README.md) for the build and caller contracts.

## Round 2

### A1 and A2. Tool identity and Cargo paths

The runner now reads K_PIN or LASER_PIN, checks agreement with the
[manifest](oracle/pins.json) and records the SHA-256 of both tools.
The Round 2 run used K `378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe`
and `rustc 1.100.1 (20ddd0171 2026-11-25)`.
[identity.py](oracle/identity.py) validates all 89 Rust inputs,
including rust-toolchain.toml, checks HEAD where available and rejects
either rustc or Cargo at a different version. The binary hashes identify
local builds. A different pair on another host records the declared
source pin and the actual hashes separately. The generated bindings'
Git banner does not authenticate those tools.

The original clean Linux check stopped at a stale compiler pin and
then failed with E0463 when rustc could not find exact_color.
[artifacts.py](oracle/artifacts.py) now takes each rlib and the
dependency directories from Cargo compiler-artifact JSON for the
harvest, direct comparison and benchmark. The runner no longer assumes
a release/deps directory. I verified the check with fresh caches.
Separate negative controls refused an edited source, a changed tool
in either position, a conflicting pin, and simulated version mismatches
for rustc and Cargo.

### A3 and C. NaNs and x86-64 lane selection

Rust chose different NaN signs for the two Display P3 triples reported
in the audit. The harvest includes both, plus HSL inputs with multiple
NaNs and infinite hues at the HWB threshold. I removed the x86-64 HSL
lane branch targeted by N5 and the corresponding matrix row masks.
The K code evaluates the original grouped arithmetic on both hosts.
Changing a NaN result to zero failed replay block 40 on all three
arms. Substituting one NaN payload for another preserves the
result under the current comparison rule.

### B. Tag refusals and MixSpace

Operation 28 stores each Rust MixSpace discriminant and the Space tag
returned by own. The K replay checks both directions for all 15 entries.
The N3 mutation exchanges D50 and D65. The N2 mutation admits space 18
in color_to_linear_srgb. N2 failed test_color_contracts and N3 failed
block 156 on all three arms. Both are permanent regression seeds.

Pilot cannot catch a failed precondition within a boolean test.
[guards.py](oracle/guards.py) reads the actual requires expressions
from the K under test and exposes them as test-only predicates.
test_color_contracts checks the last valid and first invalid values,
including tags 17 and 18, masks 15 and 16, and hue methods 3 and 4.
The native driver separately checks 34 refusals and the Wasm driver
calls 14 valid and invalid cases through the compiled exports.

### D. Wasm32 profile

Only the signed-zero tie preference varies in the K library. The
build host selects that bit for Wasm32 as well as the native build.
The oracle is host Rust. No Rust wasm32 build was compared. Both
profile replays passed all 171 tests on all four modes on macOS arm64,
including a clean archive run without a Rust tree. The second auditor
confirmed the prior 3,500-vector x86-64 stream on Linux hardware.
The new streams share the additional rows and retain the twelve
signed-zero differences. I did not run the new revision on Linux.
The full check reharvests and byte-compares the selected stream and
generated K blocks on the machine running it.

### E. Constructor

The runtime K call remains intentional. Wide::new in the test adapter
cannot be used in a Rust constant. The original color and motion suites
exercise it at runtime. The coverage note retains this limitation.

### Mutation sweep

I ran kmutate on all 24 implementation and data files, including the
seven files in the vendored number snapshot. Its default sample seeded
786 changes and reported 494 initial refusals with no timeouts.
New tests and vectors rejected 137 further changes. The remaining
155 have [individual explanations](mutation-survivors.tsv), including
127 in vendor/num. The scope of each explanation is the color port.
The [counts](oracle/mutation-counts.tsv) separate initial refusals
from the added witnesses. [research.md](research.md) describes the
rounding boundaries and the newly detected subnormal log failure.

## Round 1

### 1. Six mutations reached only by the native comparison

The Rust harvest now runs all six supplied inputs in
[audit_edges](oracle/harvest.rs). The committed replay includes the fourth
--Brand channel and its alpha, the transparent HSL blend, the Oklch
powerless-hue threshold at the supplied endpoint, overflowing slash
alpha, the low atan word for the supplied argument pair and the refusal
of #12345. It also exercises a fifth profile channel. The six corresponding
[mutations](oracle/mutations.py) change the loop bound, zero-alpha
branch, threshold, overflow guard, coefficient and hex length check.
Each must give a false result on the same block under optimized native,
ASan/UBSan and Pilot. All six failed block 38. A compile failure or
trap cannot satisfy the check.

### 2. ProPhoto equality

The red input 0.003690175621794435 with zero green and blue lands exactly
at 2^-9 in the first component before encoding. The harvest converts
this triple through the public API, also testing the adjacent doubles
and the negative red input. The ProPhoto knee mutation admits equality
to the linear branch and failed block 38.

### 3. NaN observations

The first raw observation in fa5dafe2 failed on 28 of 29 triples.
The K transfer and cube root propagate NaN inputs through arithmetic.
Operation 27 retains input patterns, including both signs and signaling
values. Under the second audit's rule, native, Wasm and K compare
results by NaN class and compare all other bits, including signed zero.

### 4. Precomputed inverses and HLG white

[transfer.lsrk](transfer.lsrk) computes all five inverses from forward
matrices with color_inv3 and evaluates the HLG reference with
color_hlg_white. The Rust conversion vectors and direct space sweep
exercise both. The matrix inverse and HLG mutations change a cofactor
and the white value respectively. Both helpers appear in the README.

### 5. Provenance

Round 2 A1 and A2 describe the current checks. The superseded guest
log remains available at commit cb3660c5.

### 6. Counts

`wc -l` gives 1,107, 446, 165 and 949. The [ledger](coverage.csv)
counts 1,718 source lines and 949 replayed test lines. The four
extra lines in the initial assignment are excluded.

### 7. Invalid tags

Numeric contracts return status 4 for invalid enum arguments. Text
writers return zero and optional conversions retain their documented
refusal values. Round 2 B covers the new replay guards.

### 8. Platform differences

The first Linux x86-64 harvest differed from arm64 at twelve signed
zero bytes. For example HSL lightness for [0, 0, -0] was -0 on
x86-64 and +0 on arm64. The vectors include every triple drawn from
positive zero, negative zero and NaN in HSL and HWB. The zero tie
mutation reverses the choice. Round 2 D records the host boundary.

## Runtime ownership

K now handles Wide::new, both directions of the MixSpace mapping,
Space::name and the refusal messages on every call. Rust stores
static-lifetime bytes, projects enum layouts, supplies empty slices for
absent words and allocates returned strings and vectors. Only constants
come from build-time K calls. The adapter's constructor loses const
callability because it crosses the ABI. Input and scratch lengths must
fit u32. The integration check compares the original color tests and
motion tree before running them against this adapter.

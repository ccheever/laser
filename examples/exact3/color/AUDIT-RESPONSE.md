# Color audit response

The new [evidence](evidence.json) records the full macOS arm64 run.
The [Linux log](oracle/linux-x86_64.json) records a separate optimized
x86-64 run. See the [interface](README.md) for caller obligations.

## 1. Six mutations reached only by the native comparison

The Rust harvest now runs all six supplied inputs in
[audit_edges](oracle/harvest.rs). The committed replay includes the fourth
--Brand channel and its alpha, the transparent HSL blend, the Oklch
powerless-hue threshold at the supplied endpoint, overflowing slash
alpha, the low atan word for the supplied argument pair and the refusal
of #12345. It also exercises a fifth profile channel. The first six
[mutations](oracle/mutations.py) change the loop bound, zero-alpha
branch, threshold, overflow guard, coefficient and hex length check.
Each must give a false result on the same block under optimized native,
ASan/UBSan and Pilot. All six failed block 38. A compile failure or
trap cannot satisfy the check.

## 2. ProPhoto equality

The red input 0.003690175621794435 with zero green and blue lands exactly
at 2^-9 in the first component before encoding. The harvest converts
this triple through the public API, also testing the adjacent doubles
and the negative red input. The ProPhoto knee mutation admits equality
to the linear branch and failed block 38.

## 3. NaN sign, payload and quieting

Commit fa5dafe2 added the cases before the K repair. The first native
comparison disagreed on 28 of 29 raw triples. For example the first
sRGB transfer returned 7ff8000000000000 for 7ff8000000000001. The cube
root left 7ff0000000000002 signaling. The reported HSL input with a
positive literal NaN gave a positive NaN in this Rust build. I retained
that input and added signed quiet and signaling payloads in each slot.

The K helpers now propagate operands through the transfer functions,
quiet signaling values with arithmetic, and preserve operation order
where multiple NaNs can meet. Native [direct comparisons](oracle/compare.rs)
use to_bits throughout. Operation 27 carries bytes past K's canonicalizing
bitcast. The native driver and [Wasm driver](oracle/wasm.js) inspect 29
triples at the ABI, including sign and payload. Two Wasm mutations check
payload loss and missing quieting. The ordinary K replay checks NaN
classification and the bits of non-NaNs. Pilot alone cannot establish
payload identity. The observed bit results are specific to the tested
builds and inputs, particularly for operations with multiple NaNs.

## 4. Precomputed inverses and HLG white

[transfer.lsrk](transfer.lsrk) computes all five inverses from forward
matrices with color_inv3 and evaluates the HLG reference with
color_hlg_white. The Rust conversion vectors and direct space sweep
exercise both. The matrix inverse and HLG mutations change a cofactor
and the white value respectively. Both helpers appear in the README.

## 5. Provenance and portability

[identity.py](oracle/identity.py) hashes both running tool files and
all 88 reference inputs against [pins.json](oracle/pins.json). It also
checks the Rust HEAD if available and rejects conflicting compiler pins.
The lane's updated compiler is dc92ac9b, superseding af0e038d in the
original port instructions. The binding banner cannot identify the
binary. An independently rebuilt pair has its own hashes and a distinct
identity label. Source revision alone cannot authenticate such a pair.
Expected SHA-256 environment variables can enforce local rebuild hashes.
Separate negative controls rejected a changed named.rs, a substituted
compiler, a substituted Lean checker and an inconsistent declared pin.

The runner reads its tools, caches and source tree from the environment.
Both generated K profiles are committed. A clean archive passed
`./check.sh k` with no Rust source tree supplied. The full check
regenerates and byte-compares the selected vectors and test blocks.

## 6. Counts

`wc -l` gives 1,107, 446, 165 and 949. The [ledger](coverage.csv)
counts 1,718 source lines and 949 replayed test lines. The four
extra lines in the initial assignment are excluded.

## 7. Invalid tags

The numeric entry points check spaces, hue methods and missing masks
at the ABI. Invalid numeric contracts return status 4. Text and
optional results retain their documented refusal values. The native
driver checks 34 refusals, including space 18 and hue 9, plus all 15
mix-space mappings in both directions.

## 8. Host-dependent zeros and NaNs

The optimized Linux x86-64 Rust harvest differed from macOS arm64 in
12 signed-zero bytes. For example HSL lightness for [0, 0, -0] was
-0 on x86-64 and +0 on arm64. HWB whiteness for [0, -0, 0] was +0
on x86-64 and -0 on arm64. The join selects the appropriate equal
operand rule. Both profiles ignore a single NaN in extrema. The
vectors include every triple from positive zero, negative zero and NaN
in HSL and HWB. The zero tie mutation reverses the selection.

I ran Linux x86-64 executables in a local offline Linux VM using
Rosetta on arm64. The guest compared all 204,228 harvested bytes,
passed all nine direct groups and replayed 123 of 123 optimized tests.
The separate Linux run covers translated x86-64 user space. The
sanitizer, Pilot, Wasm and dependent suite results are from macOS.
I also ran the x86-64 profile on macOS arm64. All four replay modes
passed 123 blocks and Wasm matched all 29 raw triples. Running
`./check.sh` on Linux x86-64 selects the Linux reference data.

## Runtime ownership

K now handles Wide::new, both directions of the MixSpace mapping,
Space::name and the refusal messages on every call. Rust stores
static-lifetime bytes, projects enum layouts, supplies empty slices for
absent words and allocates returned strings and vectors. Only constants
come from build-time K calls. The adapter's constructor loses const
callability because it crosses the ABI. Input and scratch lengths must
fit u32. The integration check compares the original color tests and
motion tree before running them against this adapter.

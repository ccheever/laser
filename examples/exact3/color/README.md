# exact-color in Laser K

Experimental port of Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The original shipping crate remains in place. See [coverage](coverage.csv)
for implementation progress. The Rust driver in oracle/ is test scaffolding.

## Shared K module

See [EXPORTS.md](EXPORTS.md) for ColorWide, ColorInterpolation and
two-endpoint sampling. The standalone [module](shared/color_sample.lsrk)
contains the K declarations needed for conversion and interpolation.
Its published declarations and the bodies copied from the library are
checked before the replay. Run `./check.sh shared` for just the importing
consumer tests on both signed-zero profiles.

## Public interface and ownership

K owns the algorithms, temporary values, failure decisions and output counts.
The caller owns input bytes, output storage and returned values. There is no
persistent state, scheduler or heap lifetime. Input slices last one call.
Publish text only on success. Discard private scratch after any failure.
A trap discards unpublished work with unknown charge. Portable lengths
and indices are u32, limiting a single text input to 4 GiB minus one byte.

| Rust API | K counterpart | State and representation |
|---|---|---|
| Rgba8 { r,g,b,a } | ColorPixel | Caller value, packed 0xRRGGBB and binary64 alpha |
| Space | `COLOR_*` u32 tags | K constants in Rust declaration order, 0 through 17 |
| Space::name, is_hdr | color_name, color_is_hdr | K spellings and predicate |
| Wide { space,c,alpha,missing } | ColorWide | Caller value, x y z, alpha, low four missing bits in component order |
| Wide::new | color_new | K clears missing bits |
| Parsed::Legacy, Wide, Current and Option::None | ColorParsed | Tags 1, 2, 3 and 0, legacy holds both packed RGB and the written value |
| parse | color_parse | K validates UTF-8, trims CSS whitespace, scans and converts |
| refusal | color_refusal, color_reason | K repairs and reparses using borrowed scratch, K message table |
| PROFILES | color_profile | K table of 12 dashed names, platform names and channel counts indexed from zero |
| parse_profiled | color_parse_profiled | K validates and normalizes the name, returns 1–4 channels and alpha or count zero |
| Wide::css | color_css | K decimal formatting and punctuation, byte length or zero |
| Wide::linear_srgb, in_srgb | color_linear_srgb, color_in_srgb | K triple and bool |
| Wide::srgb8, display_p3_8 | color_srgb8, color_display_p3_8 | K quantizes alpha and clips channels |
| srgb8_to_p3, p3_8_to_srgb | color_srgb8_to_p3, color_p3_8_to_srgb | K transforms pixels, inverse preserves alpha |
| srgb_to_linear, linear_to_srgb | color_srgb_to_linear, color_linear_to_srgb | K scalar transfer |
| rec2100_from_linear_srgb | color_rec2100_from_linear_srgb | K optional triple, refused outside HDR |
| linear_to_oklab | color_linear_to_oklab | K triple |
| MixSpace, MixSpace::own | color_mix_tag, color_mix_index, color_own | K maps Rust discriminants to Space tags in both directions and excludes HDR |
| inv3 (private) | color_inv3, color_mul | K calculates five inverses from the forward coefficients in Rust operation order |
| hlg_linear(0.75) (private) | color_hlg_white | K computes the HLG reference value with color_exp |
| MixSpace::from_linear_srgb, to_linear_srgb | color_from_linear_srgb, color_to_linear_srgb | K triples |
| HueMethod::Shorter (default), Longer, Increasing, Decreasing | COLOR_SHORTER, COLOR_LONGER, COLOR_INCREASING, COLOR_DECREASING | K tags 0–3 |
| Interpolation { space,hue }, Interpolation::OKLAB | ColorInterpolation, color_oklab | Caller value, default Oklab and shorter |
| Interpolation::parse | color_interpolation | First four word slices, empty for absent, result packs Space in bits 0–4, hue in 5–6 and consumed count above bit 7, zero on refusal |
| Interpolation::css | color_interpolation_css | K bytes, length or zero |
| hue_arc | color_hue | K adjusted second hue |
| mix | color_mix | K converts endpoints, fills missing channels and returns linear triple plus alpha |

Space tags in order are Srgb, SrgbLinear, DisplayP3, DisplayP3Linear,
A98Rgb, ProphotoRgb, Rec2020, XyzD50, XyzD65, Lab, Lch, Oklab, Oklch,
Rec2100Pq, Rec2100Hlg, Rec2100Linear, Hsl and Hwb.
MixSpace excludes the three Rec2100 values. The general transfer APIs
accept all 18 Space values. Passing an undefined tag or a missing mask
above 15 to a numeric entry point with an enum or mask contract returns
ABI status 4. Text writers use zero for an invalid tag. The optional
Rec2100 conversion returns an absent value outside the HDR set.

## Storage and lifetime

* `color_refusal` needs input length plus eight bytes of scratch within
  the u32 limit. Zero means no diagnostic, 1–7 select `color_reason`
  and `COLOR_FULL` asks the caller to retry with more space. A profile
  name buffer the size of the input suffices. Inspect only the returned
  prefix when count is nonzero.
* Provide 160 bytes for CSS, 64 for an interpolation method, 256 for
  a diagnostic, 32 for a space name or 64 each for profile names.
  Text writers return zero on insufficient space. Discard the prefix
  if a write fails. The profile table packs channel count in bits 0–7,
  name length in 8–15 and platform length in 16–31.
* K uses fixed local storage and borrowed slices. Rust in the integration
  adapter provides the caller's buffers, translates layouts and owns
  the returned String and Vec allocations required by the Rust API.
  K validates text, decides validity, computes lengths and fills the
  contents. There are no host service calls or Rust dependencies in K.
  Neither implementation performs ICC conversion.

## Reproduction

Run from this directory with `K_PIN` (or `LASER_PIN`) set to the K
revision. Set `LASER`, `LASER_LEAN_CHECK`,
`LASER_CACHE_DIR` and `CARGO_TARGET_DIR` to absolute paths.
Provide Clang (Apple Clang 21 in this run), Node and Python 3 on
PATH. The full run also needs `RUST_TREE` pointing to the pinned
Exact3 checkout or source archive, rustc and Cargo matching its
rust-toolchain.toml and the cached dependencies. The recorded run used
K `3214567e49a7c269f30b969994aa3e2fde1541a2` and
`rustc 1.100.1 (20ddd0171 2026-11-25)`.
The runner checks compiler-artifact messages for rlibs and dependency
directories. The optional benchmark uses the same discovery step.

```bash
./check.sh k
./check.sh
```

The first command builds and replays the committed K without reading a
Rust tree or invoking Cargo or rustc. The second reproduces the complete
[evidence](evidence.json). It also harvests the Rust answers, compares
the binary and K data byte for byte, checks mutations and runs both
original suites. Logs and intermediate code go into
`$CARGO_TARGET_DIR/color-check`. The optional `./check.sh bench` runs
the single workload described in [research.md](research.md).

The [join list](join) orders the library. All executable K bodies are
shared. The build host selects one data bit for equal operands of min
and max. On x86-64, platform_x86_64.lsrk sets COLOR_RIGHT_TIE to true.
On arm64, platform.lsrk sets it to false. The reference streams differ
in twelve signed-zero bytes. **Wasm32 uses the build host's profile.**
Its oracle is the host Rust build. There is no comparison with Rust
built for wasm32. A Wasm module keeps that choice when moved.

The differential compares **NaN results by class**. For every other
floating result it compares all bits, including the sign of zero. Input
rows with explicit payloads still carry those input bits. A NaN on only
one side always fails. The native and Node drivers follow the same rule.

All color declarations are in [types.lsrk](types.lsrk). The seven
vendor/num files are unchanged from the [recorded snapshot](vendor/num/SNAPSHOT).

[The pin manifest](oracle/pins.json) covers the original Cargo files,
rust-toolchain.toml, color, motion, num and the two tool binaries from this run. The runner
checks the Git revision when present and all input digests even for
an archive. It checks `$KPORT/compiler-pin` if available. A different
compiler and checker build records its actual binary hashes separately
from the declared revision. Set `LASER_SHA256` and
`LASER_LEAN_CHECK_SHA256` to enforce independent expected digests
on another build. The binding's Git banner identifies the build
directory and cannot authenticate the compiler.

## Generated comparisons

The native [generator](oracle/generated.rs) uses seed `0x5eeda11c`.
Each of one million iterations compares a CSS input through parse,
refusal and parse_profiled, a word list through Interpolation::parse,
a keyword through named and a number token through number. The public
calls use the unmodified Rust library. The private comparisons use its
named.rs and the original number and scans bodies. Counts include
repeated inputs. Invalid UTF-8 has no Rust `&str` equivalent. The
driver separately checks refusals at the K byte boundary.

The replay uses one joined file. [parity.py](oracle/parity.py) checks
the version 2 test report against every test name in that file, the
selected path, all three arms, completion and fuel. The normal run
requires exit 0 and an affirmative report. A mutation requires exit 1
and a test that returned false in all three arms. Wasm counts come from
the exported functions and the ABI calls made by [Node](oracle/wasm.js).

## Mutation checks

The full check runs the regression seeds under three-arm parity. The
separate audit sweep ran under K
`378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe`. Update 7 preserved
the implementation, replay vectors and K tests from that audit.
The sweep used the default 40-fault sample (or all candidates
if fewer) for each implementation file. Run it from the crate directory
with the following command. Replace common.lsrk with the desired file.
Use `python3 oracle/sweep.py --x86` for the x86-64 data on arm64.

```bash
kmutate common.lsrk --root . --run 'python3 oracle/sweep.py'
```

The sweep joins the copied K, compiles with Lean and forced checks and
executes each exported test against the committed blocks. See the
[per-file counts](oracle/mutation-counts.tsv), [equivalent changes](mutation-survivors.tsv)
and [audit response](AUDIT-RESPONSE.md). The sample reflects the code
before the added witnesses. Changes to the input file can change which
lines the same seed chooses.

## Integration boundaries

The offline workspace uses copies of the pinned members, their lock
entries and their release settings. The replacement color crate drops
both Rust dependencies and all production functions. Rust declarations
preserve enum and field layouts. The adapter calls K at runtime for the
constructor, names, messages, space mappings and all color algorithms.
It retains the backing storage needed for static string references.
Only Rust constants use build-time answers from K.

A separate [adapter check](oracle/observe.rs) compares each of the
24 public entries and two private test probes with Rust. It observes
successful K calls in a scratch copy of the generated bindings.
For each entry it then returns the same value early. The missing calls
must cause the trace comparison to fail even when the values match.
This includes the calls that fill the storage for static strings.
Neither integration suite uses the instrumented copy.

The foreign call means the adapter's Wide::new is callable at runtime
only. The unmodified color and motion tests need no const invocation.
Input and scratch lengths must fit u32. In particular, the adapter's
refusal buffer requires eight extra bytes. The Rust implementation
can represent larger inputs on a 64-bit host.

## Scaffolding excluded from coverage

Physical counts include blank lines and comments.

| Area | Lines |
|---|---:|
| Oracle code, runners, benchmark and probes under oracle/ excluding adapter and generated blocks | 2,802 |
| check.sh and tests.lsrk | 191 |
| Importing K tests in shared/ | 40 |
| Generated K distribution in shared/ | 1,133 |
| oracle/adapter/ including the table generator | 255 |
| Data in cases.txt and names.txt | 479 |
| Generated Rust bindings with probes | 613 |
| Generated Rust declarations and constants | 120 |
| Generated K blocks per profile | 636 |

The workspace generator counts once in the oracle row. The binary vectors,
pin manifest and mutation ledgers are data. The
original test file remains Rust and its 949 lines count as replayed.

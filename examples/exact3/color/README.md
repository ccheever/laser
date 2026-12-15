# exact-color in Laser K

Experimental port of Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The original shipping crate remains in place. See [coverage](coverage.csv)
for implementation progress. The Rust driver in oracle/ is test scaffolding.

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
| MixSpace, MixSpace::own | color_own | Use corresponding Space tags directly, omit the three HDR tags |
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
Only pass declared tags and valid masks as with the corresponding Rust types.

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

In the color lane with its pinned compiler, reference tree, cached
Cargo dependencies, Clang, Rust, Python 3 and Node available, run

```bash
source /Users/ccheever/k-port/lanes/color/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/color"
./check.sh
```

The [join list](join) is the build order. All shared color records are
in [types.lsrk](types.lsrk). The seven files under vendor/num are
unchanged from the [recorded snapshot](vendor/num/SNAPSHOT).
[check.sh](check.sh) rebuilds the library with Lean, regenerates and
byte-compares [vectors.bin](oracle/vectors.bin), runs native parity,
Wasm32, direct comparisons and mutations, then runs the original
color and motion tests via the adapter. Logs and generated code live
in `$LANE_ROOT/scratch`. Successful completion writes
[evidence.json](evidence.json). Run `./check.sh bench` separately
for the paired css-oklab-pixel baseline in [research.md](research.md).

The harness builds a small offline workspace from copies of the pinned
members, their lock entries and workspace release profile. Integration
removes color's original functions and both Rust dependencies from
the replacement crate. Only the Rust type declarations and unchanged
tests survive. The adapter generates constants, static strings and private
matrix values by calling K at build time. The const Wide constructor
assembles a Rust record with the missing mask obtained from K.
The generated bindings enforce slice length and ABI preconditions.
This experimental adapter assumes the lengths above fit u32.

## Scaffolding excluded from port coverage

Physical line counts include comments and blanks.

| Area | Lines |
|---|---:|
| Oracle, runners, benchmark and test-only probes under oracle/ excluding adapter/ and data | 1,513 |
| check.sh and the K storage test | 29 |
| oracle/adapter/ including the table generator and build script | 280 |
| Data in cases.txt and names.txt | 479 |
| Generated Rust bindings with probes | 586 |
| Generated Rust declarations and tables | 152 |
| Generated K vector blocks | 476 |

The shared 51-line workspace generator in oracle/reference.py counts
once in the oracle row. The binary vectors are data. The original tests
remain Rust and their 950 lines are recorded as replayed.

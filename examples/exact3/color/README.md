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
| Space | COLOR_* u32 tags | K constants in Rust declaration order, 0 through 17 |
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

## Reproduction

From this directory in the lane, use Bash with the pinned tools available.

```bash
source ../../../../lane-env.sh
bash oracle/check.sh
cargo test --manifest-path "$LANE_ROOT/scratch/reference/Cargo.toml" --release --offline --locked -p exact-color
python3 oracle/mutations.py
```

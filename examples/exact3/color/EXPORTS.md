# Color exports for kernel/style

| Rust item | K interface | File to vendor | Waiting source lines |
|---|---|---|---:|
| Wide | ColorWide, color_new, color_components, color_linear_srgb | [shared/color_sample.lsrk](shared/color_sample.lsrk) | 1,741 |
| Interpolation and mix | ColorInterpolation, color_oklab, color_mix, ColorMixedColor, color_mix_tag, color_mix_index | [shared/color_sample.lsrk](shared/color_sample.lsrk) | 1,326 |

The line counts describe consumer requests and overlap in gradient.rs.
Color coverage is unchanged. The [importing tests](shared/color_sample_tests.lsrk)
show how to lend a slice of stops and sample a pair.

## Vendor one module

Copy `shared/color_sample.lsrk` and [LIBM-LICENSE.txt](LIBM-LICENSE.txt)
beside the importing K file. The checked-in module uses the arm64
signed-zero tie rule. These installation commands run from
the color directory. Use the one matching the build host, including for
Wasm32. Set `DEST` to the consumer directory.

```sh
# arm64
python3 oracle/share.py --vendor "$DEST"
# x86-64
python3 oracle/share.py --vendor "$DEST" --x86-64
```

The x86-64 variant changes the single COLOR_RIGHT_TIE setting for
equal RGB extrema. Both variants have the same public interface.
All math and missing-channel handling run in K. No Rust tree, number
snapshot or separate math library is required by the consumer.

Import each type directly from its defining file. Use one copy per
module graph. For a flat join already containing the full color port,
call the same definitions from that join. Appending the shared file too
would duplicate names. Keep the existing style `shared/color.lsrk`
for packed registry IDs. The module here takes the resolved values.

## Wide

The caller owns each value. The three authored components and alpha
are binary64. Preserve all four missing flags in the low bits of
`missing`. Bits 0, 1, 2 and 3 correspond to x, y, z and alpha.
Zero means all four were specified. `color_new` clears the mask.
Construct ColorWide directly to preserve missing channels.

`color_components` returns the three authored numbers.
`color_linear_srgb` converts them to extended linear sRGB. The
caller retains alpha and the mask. Neither call repairs a stop
against a neighbor. Values and slices remain owned by the caller.

| Space tag | Meaning |
|---|---|
| 0–3 | sRGB, linear sRGB, Display P3, linear Display P3 |
| 4–6 | A98 RGB, ProPhoto RGB, Rec. 2020 |
| 7–8 | XYZ D50, XYZ D65 |
| 9–12 | Lab, Lch, Oklab, Oklch |
| 13–15 | Rec. 2100 PQ, HLG, linear |
| 16–17 | HSL, HWB |

## Interpolation

Use the Space tags above in `how.space`, excluding 13–15. All 18
are valid on the input stops. Translate a Rust MixSpace discriminant
with `color_mix_tag` and reverse it with `color_mix_index`. Both
return 19 for an invalid mapping. Hue tags 0–3 mean shorter, longer,
increasing and decreasing. `color_oklab()` gives space 11 and hue 0.

```text
from "color_sample.lsrk" import ColorWide, ColorInterpolation, ColorMixedColor, color_mix

pub fn sample(a,b: ColorWide,t: f64,how: ColorInterpolation) -> ColorMixedColor:
	return color_mix(a:,b:,t:,how:)
```

`color_mix` converts both endpoints, carries analogous missing
components, handles powerless hue, and repairs each missing channel
from its neighbor. Two missing values become zero. It interpolates
with premultiplied alpha and the selected hue arc, then returns
unclipped linear sRGB in x, y, z and a separate alpha. It uses t as
supplied. For a missing middle stop, sample the previous pair at 1.0
and the next pair at 0.0. Keep both results at the same stop position.
Neither input changes.

## Fixed K declarations

The check compares the published module to the original K bodies
and checks these public declarations in order. Run `./check.sh shared`
to exercise both profiles through a separate importing module.

```text
pub record ColorTriple:
	x: f64
	y: f64
	z: f64
pub record ColorWide:
	x: f64
	y: f64
	z: f64
	alpha: f64
	space: u32
	missing: u32
pub record ColorMixedColor:
	x: f64
	y: f64
	z: f64
	alpha: f64
pub record ColorInterpolation:
	space: u32
	hue: u32
pub fn color_new(space: u32,c: ColorTriple,alpha: f64) -> ColorWide:
pub fn color_components(w: ColorWide) -> ColorTriple:
pub fn color_linear_srgb(w: ColorWide) -> ColorTriple:
pub fn color_oklab() -> ColorInterpolation:
pub fn color_mix(a,b: ColorWide,t: f64,how: ColorInterpolation) -> ColorMixedColor:
pub fn color_mix_tag(index: u32) -> u32:
pub fn color_mix_index(space: u32) -> u32:
```

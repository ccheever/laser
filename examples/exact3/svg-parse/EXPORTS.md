# SVG imports for kernel/style

These K record layouts and operation names are stable. The waiting lines
come from [style's needs](../kernel/style/NEEDS.md). The rows overlap.

| Rust type | Waiting lines | Records and operations to import |
|---|---:|---|
| Path | 721 | [svg_core.lsrk](shared/svg_core.lsrk) provides `SvgPath`, `SvgSeg`, `svg_parse_d`, `svg_length`, `svg_bounds` and `svg_transformed`. [svg_storage.lsrk](shared/svg_storage.lsrk) provides `SvgStorage`, `SvgPathRef`, `SvgCommand`, `svg_retain_path`, `svg_path_segment` and `svg_path_command`. |
| Affine | 314 | [svg_core.lsrk](shared/svg_core.lsrk) provides `SvgAffine`, `SvgPoint`, `svg_identity`, `svg_is_identity`, `svg_mul`, `svg_invert`, `svg_apply`, `svg_translate`, `svg_scale` and `svg_rotate`. |
| TransformList | 187 | [svg_core.lsrk](shared/svg_core.lsrk) provides `SvgTransform`, `svg_parse_transforms`, `svg_function_matrix`, `svg_matrix`, `svg_is_finite` and `svg_css`. [svg_storage.lsrk](shared/svg_storage.lsrk) provides `SvgTransformList`, `svg_retain_transforms`, `svg_transform_at` and `svg_write_transform`. |
| ViewBox | 177 | [svg_core.lsrk](shared/svg_core.lsrk) provides `SvgBox`, `svg_parse_view_box` and `svg_view_box_transform`. [svg_storage.lsrk](shared/svg_storage.lsrk) adds `svg_view_box_rect` for a positioned destination. |

## Files to vendor

Copy the following files unchanged beside the importing K file. Import
each type directly from its defining module, including the result types.
The [example consumer](oracle/shared_tests.lsrk) uses only these files.

- [svg_core.lsrk](shared/svg_core.lsrk) and [svg_storage.lsrk](shared/svg_storage.lsrk)
- [svg_decimal.lsrk](shared/svg_decimal.lsrk), [svg_math.lsrk](shared/svg_math.lsrk)
  and [libm-LICENSE.txt](shared/libm-LICENSE.txt)
- One file named `svg_profile.lsrk`. Use [the x86-64 file](shared/x86_64/svg_profile.lsrk)
  for the x86-64 Rust reference or [the default file](shared/svg_profile.lsrk)
  for arm64. Use that same file for Wasm. See [signed-zero ties](README.md#reference-and-comparisons).

From this directory, set `out` to the directory holding the importing file.

```bash
mkdir -p "$out"
cp shared/svg_core.lsrk shared/svg_storage.lsrk shared/svg_decimal.lsrk shared/svg_math.lsrk shared/libm-LICENSE.txt "$out/"
case "${SVG_TARGET:-$(clang -dumpmachine)}" in
    x86_64*) cp shared/x86_64/svg_profile.lsrk "$out/" ;;
    *) cp shared/svg_profile.lsrk "$out/" ;;
esac
cp oracle/shared_tests.lsrk "$out/"
"$LASER" test "$out/shared_tests.lsrk" --target=native64
```

## Retention and projection

The caller owns a writable `Slice[u32]` and a matching `SvgStorage(used: 0)`.
Lend them separately from the parse buffers. Both retain calls check the
entire source and destination capacity before copying. Failure leaves the
cursor and words unchanged. Success advances `used` by the number of words
copied. Keep the returned numeric records in K tables or arrays. Offsets
survive copying the used prefix to a larger store. Reusing the store from
zero invalidates its previous references.

### Paths

`svg_parse_d` fills seven words per segment and nine per authored command.
`SvgPath` holds `segments, commands: u32` and `whole, full: bool`. A syntax
error preserves completed commands. Require `whole` for clip paths. Retry
`full` with more room. `svg_retain_path` refuses a full parse and accepts
a completed prefix. For caller-built geometry pass a path with zero
commands and an empty command slice.

`SvgPathRef` holds four u32 fields in order, `first, segments, commands,
whole`. Check `segments != 0xffffffff` before use. The first segment begins
at word `first`. The commands follow the segments. The whole flag is 0 or 1.

```text
let saved=svg_retain_path(p:,rows:,cmds:,edit pool:,edit words:)
if saved.segments==0xffffffff: return false
let run=words.tail(saved.first)
let distance=svg_length(rows: run,n: saved.segments)
let box=svg_bounds(rows: run,n: saved.segments)
```

- `svg_path_segment` takes a zero-based segment index. `SvgSeg` carries
  a u32 kind and six f32 fields `x1, y1, x2, y2, x, y`. Kinds 1–4 mean
  Move, Line, Cubic and Close. Kind 0 means no such row.
- `svg_path_command` takes a zero-based command index. `SvgCommand` starts
  with three u32 fields `verb, first, end` followed by seven f32 absolute
  arguments `a` through `g`. The uppercase ASCII verb is zero on failure.
  The segment interval `[first,end)` is relative to the path. A repeated
  close can have an empty interval. One arc can cover several cubics.
- `svg_transformed` writes projected segments into a separate buffer.
  `svg_parse_points` and `svg_polyline` build segment runs from point pairs.
  `svg_segment` and `svg_store` are low-level operations. Supply a word
  offset `i` with seven accessible words starting there. All float words
  store the original binary32 bits.

### Affines and transforms

`SvgAffine` holds six f32 fields `a,b,c,d,e,f` then `ok: bool`.
Check `ok` before using an inverse or a composed matrix. `svg_mul(a:,b:)`
applies b first. `svg_apply` returns `SvgPoint(x,y)` in binary32.
`svg_rotate` takes degrees. `svg_parse_length` returns `SvgNumber(value,ok)`.

`svg_parse_transforms` returns a row count, 0xffffffff for invalid text
or 0xfffffffe for short storage. Allow seven words per row, up to
`svg_transform_max()` rows for parsed lists. `SvgTransform` holds a u32
kind and six f32 fields `x,y,z,d,e,f`. Kinds 1–5 mean matrix, translate,
scale, rotate and skew. `svg_write_transform` takes a row index. The
low-level reader `svg_get_transform` takes the word offset of a complete row.

`svg_retain_transforms` returns `SvgTransformList(first,count)`, both u32.
A failed copy sets `count` to 0xffffffff. `svg_transform_at` projects one
row by index, returning kind 0 for an invalid index. Use
`rows: words.tail(list.first),n: list.count` with `svg_matrix`,
`svg_is_finite` and `svg_css`. The CSS writer returns the number of bytes
or 0xffffffff on failure. Discard partial output on failure.

### View boxes

`SvgBox` holds four f32 fields `x,y,width,height` followed by `ok: bool`.
`svg_view_box_transform` accepts the parsed box, preserveAspectRatio
bytes and viewport width and height. Pass empty bytes for the default
alignment. An absent box gives identity. A box with zero area gives an
invalid affine. `svg_view_box_rect` takes a second `SvgBox` as destination,
checks its presence and adds its origin to the resulting translation.

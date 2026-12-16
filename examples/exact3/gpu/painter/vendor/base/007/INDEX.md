# Base snapshot 007

The TOML reader was checked with compiler `335a4d4504eec71fe52b2eec6c4cfcbad0c7b039` and
`rustc 1.100.1 (20ddd0171 2026-11-25)`.
155 functions in 32 K files. Every public signature from 006 survives.
The non-TOML modules and their original evidence carry over unchanged
from [006](../006/INDEX.md). See [base contracts](../../README.md)
and [JSON instructions](../../JSON.md).

## TOML migration

**Update the event stride from 13 to 16 u32 words.** Change all buffer
reservations, offset calculations and row counts together. The root
is at word zero. A conservative reservation is 16 × (input bytes + 2)
words and one byte of text per input byte, subject to the u32 length
limit. Use the reader and position modules in this release with fields,
number and text from this directory, staged as siblings.

The reader maintains an AVL key index, checks duplicate and extension
errors before deferred conversion, and preserves the numeric type when
a dotted key or header extends an overflowing float. The matching
[diagnostic formatter](../../toml/diagnostic.lsrk) consumes the error
words. See [the event format](../../toml/README.md), [adapter guide](../../toml/ADOPT.md)
and [the TOML verification run](toml/evidence.json). Only the reader
and position modules are included in the numbered TOML directory.

## Files to copy

* Keep fields.lsrk beside number, vector, cursor and json.
* Pull needs text and radix. Ignore and ascii each need radix.
* JSON needs fields, number, pull, text and radix. Move all JSON readers
  and radix together to preserve strict Unicode escape syntax.
* Compile sizes with an explicit target. Arena vectors require hosted execution.
* For libm join all 12 files in lexical order. Keep libm-LICENSE.txt.
  See [scalar contracts](../../libm/README.md) and [rerun](libm/evidence.json).

SHA-256 hashes below cover the complete K sources.

## ascii.lsrk

SHA-256 `b3c8c1fc295fdc45df15a74e0f756f2efa09279d63547c49d411dedd2ca1261f`

```text
from "radix.lsrk" import base_nibble, base_hex_digit
pub fn base_ascii_byte(c: u8, upper: bool) -> u8:
pub fn base_ascii_eq(a, b: Slice[u8]) -> bool:
pub fn base_percent_custom(s, mask: Slice[u8], edit dst: Slice[u8]) -> i64:
pub fn base_percent(s: Slice[u8], set: u32, edit dst: Slice[u8]) -> i64:
pub fn base_percent_decode(s: Slice[u8], edit dst: Slice[u8]) -> i64:
```

## checksum.lsrk

SHA-256 `74e8fd528a477fc9f764e8014199b36aa470b99ad691cfe9b21c1e5cf126cdc1`

```text
pub fn base_fnv64(prior: u64, s: Slice[u8]) -> u64:
pub fn base_crc32(prior: u32, s: Slice[u8], castagnoli: bool) -> u32:
```

## codec.lsrk

SHA-256 `db2f0b76531ebe7c51660f2c84f2b0fe93a50cc98879df019fcfa2a93f7d0d2f`

```text
pub fn base_hex(s: Slice[u8], edit dst: Slice[u8]) -> i64:
pub fn base_unhex(s: Slice[u8], edit dst: Slice[u8]) -> i64:
pub fn base_encode64(s: Slice[u8], edit dst: Slice[u8]) -> i64:
pub fn base_decode64(s: Slice[u8], edit dst: Slice[u8]) -> i64:
```

## cursor.lsrk

SHA-256 `c0ad61adc6590d8657d73cf2a868f70bb95a8f10b03e5ef155556e4dff8272f2`

```text
from "fields.lsrk" import BaseCursor
pub fn base_reserve(edit state: Slice[u32], limit, n: u32) -> i64:
pub fn base_read_le(s: Slice[u8], edit state: Slice[u32], n: u32) -> u64:
pub fn base_write_le(edit dst: Slice[u8], edit state: Slice[u32], x: u64, n: u32) -> bool:
pub fn base_append(s: Slice[u8], edit dst: Slice[u8], edit state: Slice[u32]) -> bool:
```

## digest.lsrk

SHA-256 `686bfe412fec42ca0b68242ac6e19506d4f87f3c2df9b020ab2e8d630670c3aa`

```text
pub fn crypto_digest(sha: u32,data: Slice[u8],edit dst: Slice[u8]) -> u32:
pub fn base_sha256(s: Slice[u8], edit dst: Slice[u8]) -> u32:
pub fn base_sha384(s: Slice[u8], edit dst: Slice[u8]) -> u32:
pub fn base_sha512(s: Slice[u8], edit dst: Slice[u8]) -> u32:
```

## fields.lsrk

SHA-256 `05063c8d6ec91a38418759f5bcba48064cafaa9627c9fd4c8435560f88aba581`

```text
pub record base_Decimal:
	bits: u64
	status: u32

pub record base_Width:
	p: u32
	min_e: i64
	max_e: i64
	min_k: i64
	max_k: i64
	sign: u64
	inf: u64
	nan: u64
	limit: u64
	power: i64

pub record BaseJsonStep:
	end: u32
	written: u32
	status: i64

pub record BasePair:
	first: u64
	second: u64

pub record BaseCursor:
	pos: u32
	err: u32
```

## ignore.lsrk

SHA-256 `12e2a103a2788b9775a96ce3ff567df1c2ff0dbe981da52d278c6602750e73ba`

```text
from "radix.lsrk" import base_hex4_strict
pub fn base_ignore(s: Slice[u8], start: u32, edit stack: Slice[u8]) -> i64:
pub fn base_skip_field(s: Slice[u8], edit state: Slice[u32], edit stack: Slice[u8]) -> i64:
```

## json.lsrk

SHA-256 `9e301fafa6b636eecddda9186b4b2f912d17d5177a0bd1bab36d8f616c13e4d2`

```text
from "fields.lsrk" import BaseJsonStep
from "text.lsrk" import base_validate, base_scalar, base_encode_scalar
from "radix.lsrk" import base_hex4_strict
from "number.lsrk" import base_display
from "pull.lsrk" import base_read_number, base_pull
pub fn base_quote(s: Slice[u8], edit dst: Slice[u8]) -> i64:
pub fn base_accept(s: Slice[u8]) -> bool:
pub fn base_json(s: Slice[u8], edit tape: Slice[u32], edit dst: Slice[u8]) -> i64:
pub fn base_json_pretty(s: Slice[u8], edit tape: Slice[u32], edit dst: Slice[u8]) -> i64:
pub fn base_unquote(s: Slice[u8], start: u32, edit next: Slice[u32], edit dst: Slice[u8]) -> i64:
```

## merge.lsrk

SHA-256 `bc5485e9e6d7f71ebde29c7a80703d04cfbe8dbf4093c8072ce3ae1216649c6d`

```text
pub fn base_merge(keys: Slice[u64], order: u32, edit p: Slice[u32], edit work: Slice[u32]) -> bool:
pub fn base_binary_search(keys: Slice[u64], p: Slice[u32], key: u64, order: u32) -> i64:
```

## narrow.lsrk

SHA-256 `ef9734a3d85998339fccadb703b2180d11afe41fc3d14d740fb9cf411f90cb82`

```text
pub fn base_to_u32(n: u64) -> i64:
pub fn base_to_u16(n: u64) -> i64:
pub fn base_to_u8(n: u64) -> i64:
pub fn base_signed_u32(n: i64) -> i64:
pub fn base_to_i32(n: i64) -> i64:
pub fn base_extent(count: u64, stride, prefix: u32) -> i64:
```

## number.lsrk

SHA-256 `19fd12c61a34c726c50edc41fd13807c99934d4a04789f03fcfea35446cfbbee`

```text
from "fields.lsrk" import base_Decimal, base_Width
pub fn base_float(s: Slice[u8], single: bool, edit dst: Slice[u64]) -> u32:
pub fn base_integer(s: Slice[u8], is_signed: bool, edit dst: Slice[u64]) -> u32:
pub fn base_digits(bits: u64, is_signed: bool, edit dst: Slice[u8]) -> i64:
pub fn base_display(bits: u64, single, json: bool, edit dst: Slice[u8]) -> i64:
```

## order.lsrk

SHA-256 `e66a664c39f0599ad640be9e117f1a8d75e56d31522b38bfe1152c9d34707155`

```text
pub fn base_sort32(keys: Slice[u32], edit p: Slice[u32]) -> bool:
pub fn base_lower32(keys: Slice[u32], p: Slice[u32], key: u32) -> i64:
pub fn base_sort64(keys: Slice[u64], edit p: Slice[u32]) -> bool:
pub fn base_lower64(keys: Slice[u64], p: Slice[u32], key: u64) -> i64:
pub fn base_sort_signed(keys: Slice[u64], edit p: Slice[u32]) -> bool:
pub fn base_lower_signed(keys: Slice[u64], p: Slice[u32], key: i64) -> i64:
```

## pull.lsrk

SHA-256 `cdf7a49d5501f960ca102ca7f014a4857ff51080046159afc4c6776985875595`

```text
from "text.lsrk" import base_scalar
from "radix.lsrk" import base_hex4_strict
pub fn base_read_number(s: Slice[u8], start: u32, edit state: Slice[u32]) -> u32:
pub fn base_pull(s: Slice[u8], edit state: Slice[u32]) -> u32:
```

## radix.lsrk

SHA-256 `51ee41282c02c0a3dd071fbb325107000222a7f1e57ded1d041cedb8ce88e76a`

```text
pub fn base_nibble(c: u32) -> u32:
pub fn base_hex_digit(n: u32, upper: bool) -> u8:
pub fn base_hex4(s: Slice[u8], at: u32) -> u32:
pub fn base_hex4_strict(s: Slice[u8], at: u32) -> u32:
pub fn base_padded(x: u64, hex, upper: bool, width, at: u32, edit dst: Slice[u8]) -> i64:
```

## sizes.lsrk

SHA-256 `108709305f490a90445833841dd15cb1bb6bdbd10e60c54672691c710776ad92`

```text
pub fn base_usize_u32(n: usize) -> i64:
pub fn base_fits_usize(n: u64) -> bool:
```

## table.lsrk

SHA-256 `59dc63374a7259c14ccacf67f4a3920ae7355d2788279fb4199f419591913aaa`

```text
pub fn base_map64(edit slots: Slice[u64], key: u64, op, value: u32) -> u64:
pub fn base_map_bytes(edit slots: Slice[u64], data: Slice[u8], at, n, op, value: u32) -> u64:
pub fn base_bit(edit words: Slice[u64], id, op: u32) -> u32:
```

## text.lsrk

SHA-256 `dc0a4d870ca6474b0e65019bef5210c809c309cb76709fe9351e403344cee866`

```text
pub fn base_compare(a, b: Slice[u8]) -> i32:
pub fn base_find(s, needle: Slice[u8], start: u32) -> i64:
pub fn base_split(s: Slice[u8], sep: u8, edit ends: Slice[u32]) -> i64:
pub fn base_ascii(edit s: Slice[u8], upper: bool) -> u32:
pub fn base_scalar(s: Slice[u8], at: u32) -> u64:
pub fn base_validate(s: Slice[u8]) -> u64:
pub fn base_case(s: Slice[u8], upper: bool, edit dst: Slice[u8]) -> i64:
pub fn base_encode_scalar(x, at: u32, edit dst: Slice[u8]) -> i64:
pub fn base_alphabetic(x: u32) -> bool:
pub fn base_numeric(x: u32) -> bool:
pub fn base_alphanumeric(x: u32) -> bool:
pub fn base_whitespace(x: u32) -> bool:
pub fn base_control(x: u32) -> bool:
pub fn base_uppercase(x: u32) -> bool:
pub fn base_lowercase(x: u32) -> bool:
pub fn base_char_case(x: u32, upper: bool, edit dst: Slice[u32]) -> i64:
```

## vector.lsrk

SHA-256 `c34048a48be86b695fb114e2f7d3dc3f0c598147befe4b224f17a297e0092523`

```text
from "fields.lsrk" import BasePair
pub fn base_bytes(src: Slice[u8], ops: Slice[u64], edit dst: Slice[u8], edit trace: Slice[u64]) -> i64:
pub fn base_records(src: Slice[u64], ops: Slice[u64], edit dst: Slice[u64], edit trace: Slice[u64]) -> i64:
```

## libm/binary.lsrk

SHA-256 `bd91c260bb30e0abb27e8a892a40cfa0931a762e3779b4b9ef7a593418ed6144`

```text
pub fn base_exp2(x: u64) -> u64:
pub fn base_exp2f(x: u32) -> u32:
```

## libm/cube.lsrk

SHA-256 `b0dcd6984cf9c8d6a96d9b22198a676ba76404f12b74de3ed4a693b36986693c`

```text
pub fn base_cbrt(x: u64) -> u64:
pub fn base_cbrtf(x: u32) -> u32:
```

## libm/elementary.lsrk

SHA-256 `aa93d28e55523a3a98f04075c9ffcc24d0afdfced6d662c9d7de9b2bf6cfbce7`

```text
pub fn base_exp(x: u64) -> u64:
pub fn base_expm1(x: u64) -> u64:
pub fn base_log(x: u64) -> u64:
pub fn base_log1p(x: u64) -> u64:
pub fn base_log2(x: u64) -> u64:
pub fn base_log10(x: u64) -> u64:
pub fn base_pow(x,y: u64) -> u64:
pub fn base_sin(x: u64) -> u64:
pub fn base_cos(x: u64) -> u64:
pub fn base_sincos(x: u64,cosine: bool) -> u64:
pub fn base_tan(x: u64) -> u64:
pub fn base_asin(x: u64) -> u64:
pub fn base_acos(x: u64) -> u64:
pub fn base_atan(x: u64) -> u64:
pub fn base_atan2(y,x: u64) -> u64:
pub fn base_expf(x: u32) -> u32:
pub fn base_expm1f(x: u32) -> u32:
pub fn base_logf(x: u32) -> u32:
pub fn base_log1pf(x: u32) -> u32:
pub fn base_log2f(x: u32) -> u32:
pub fn base_log10f(x: u32) -> u32:
pub fn base_powf(x,y: u32) -> u32:
pub fn base_sinf(x: u32) -> u32:
pub fn base_cosf(x: u32) -> u32:
pub fn base_sincosf(x: u32,cosine: bool) -> u32:
pub fn base_tanf(x: u32) -> u32:
pub fn base_asinf(x: u32) -> u32:
pub fn base_acosf(x: u32) -> u32:
pub fn base_atanf(x: u32) -> u32:
pub fn base_atan2f(y,x: u32) -> u32:
```

## libm/fused.lsrk

SHA-256 `ac45d59cd5a49d1d02407f7f9c7d0b43be79c4203c8a1d91100c59a6c2f335de`

```text
pub fn base_fma(x,y,z: u64) -> u64:
pub fn base_fmaf(x,y,z: u32) -> u32:
```

## libm/integral.lsrk

SHA-256 `7ccb5fd3de2311315ced634a72fb13065927b571d2387c868ba661c5d41a8caa`

```text
pub fn base_fabs(x: u64) -> u64:
pub fn base_copysign(x,y: u64) -> u64:
pub fn base_trunc(x: u64) -> u64:
pub fn base_floor(x: u64) -> u64:
pub fn base_ceil(x: u64) -> u64:
pub fn base_round(x: u64) -> u64:
pub fn base_roundeven(x: u64) -> u64:
pub fn base_fract(x: u64) -> u64:
pub fn base_signum(x: u64) -> u64:
pub fn base_to_degrees(x: u64) -> u64:
pub fn base_to_radians(x: u64) -> u64:
pub fn base_powi(x: u64,n: i32) -> u64:
pub fn base_fabsf(x: u32) -> u32:
pub fn base_copysignf(x,y: u32) -> u32:
pub fn base_truncf(x: u32) -> u32:
pub fn base_floorf(x: u32) -> u32:
pub fn base_ceilf(x: u32) -> u32:
pub fn base_roundf(x: u32) -> u32:
pub fn base_roundevenf(x: u32) -> u32:
pub fn base_fractf(x: u32) -> u32:
pub fn base_signumf(x: u32) -> u32:
pub fn base_to_degreesf(x: u32) -> u32:
pub fn base_to_radiansf(x: u32) -> u32:
pub fn base_powif(x: u32,n: i32) -> u32:
```

## libm/logarithm.lsrk

SHA-256 `e10efc62537b4dcd1dcff75daba64ef7c7e5b83f3bcff8fbae207a8031436df0`

## libm/power.lsrk

SHA-256 `7e96842d2aa9c56f4d76c47fcfb5cfa3dd773a37283bebbd60345f846441af41`

## libm/remainder.lsrk

SHA-256 `ca7e19ee403f832959c0e69dd432005350dd345b96b8745080f66a9565c45e6f`

```text
pub fn base_fmod(x,y: u64) -> u64:
pub fn base_rem_euclid(x,y: u64) -> u64:
pub fn base_fmodf(x,y: u32) -> u32:
pub fn base_rem_euclidf(x,y: u32) -> u32:
```

## libm/roots.lsrk

SHA-256 `33f15f4b17fc806176494a2dc40c905723da370db325e027439c548f43a42876`

```text
pub fn base_hypot(x,y: u64) -> u64:
pub fn base_sqrt(x: u64) -> u64:
pub fn base_sqrtf(x: u32) -> u32:
pub fn base_hypotf(x,y: u32) -> u32:
```

## libm/selection.lsrk

SHA-256 `21a0ae04f7717453bbeda9fcfb419152a50a994d80298061fd8445eb15e43b72`

```text
pub fn base_fmin(x,y: u64) -> u64:
pub fn base_fminf(x,y: u32) -> u32:
pub fn base_fmax(x,y: u64) -> u64:
pub fn base_fmaxf(x,y: u32) -> u32:
pub fn base_next_up(x: u64) -> u64:
pub fn base_next_upf(x: u32) -> u32:
pub fn base_next_down(x: u64) -> u64:
pub fn base_next_downf(x: u32) -> u32:
```

## libm/single.lsrk

SHA-256 `0a2e65368135a83af9c547987be6bc90761ee61eac42ba2bb647ac5bac477a9a`

## libm/trig.lsrk

SHA-256 `0be6a8e77d534166b0d3e27d7a9d870d46d698223650bda6b66e6a350d446283`

## toml/position.lsrk

SHA-256 `68fea4b0e810e633b817475f698976010e8883e5db228199014dd9c8537d17a7`

```text
from "text.lsrk" import base_validate
pub fn base_toml_position(s: Slice[u8], index: u32) -> u64:
```

## toml/reader.lsrk

SHA-256 `d6f006aaa4cdc20083c7b6554fbc1810fdab301c4231283d60f122385497f7f7`

```text
from "text.lsrk" import base_validate, base_compare
from "number.lsrk" import base_float
pub fn base_toml_balance(edit e: Slice[u32], n: u32) -> u32:
pub fn base_toml_get(events: Slice[u32], text: Slice[u8], parent: u32, key: Slice[u8]) -> u32:
pub fn base_toml(s: Slice[u8], edit events: Slice[u32], edit text: Slice[u8]) -> i64:
pub fn base_toml_sorted(s: Slice[u8], edit events: Slice[u32], edit text: Slice[u8]) -> i64:
```

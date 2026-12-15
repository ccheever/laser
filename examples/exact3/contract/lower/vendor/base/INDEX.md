# Base snapshot 004

Copy these files unchanged. Source SHA-256 and public K signatures follow.
The compiler pin is `dc92ac9bdf9c69cb80b57c2959c232341494323a`. See ../../README.md for status and storage contracts.
Arena vectors require hosted native execution.

Copy fields with number, vector, cursor and json. JSON also needs pull, text, radix and number.
Pull needs text and radix. Ignore needs radix.
See [JSON](../../JSON.md) for events and [adoption notes](../../ADOPT.md) for SHA-2 provenance.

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

## text.lsrk

SHA-256 `4214be60be35e992e01b32eb515a321d2302b6bcdbab353c0c5bdea8781bab3f`

```text
pub fn base_compare(a, b: Slice[u8]) -> i32:
pub fn base_find(s, needle: Slice[u8], start: u32) -> i64:
pub fn base_split(s: Slice[u8], sep: u8, edit ends: Slice[u32]) -> i64:
pub fn base_ascii(edit s: Slice[u8], upper: bool) -> u32:
pub fn base_scalar(s: Slice[u8], at: u32) -> u64:
pub fn base_validate(s: Slice[u8]) -> u64:
pub fn base_case(s: Slice[u8], upper: bool, edit dst: Slice[u8]) -> i64:
pub fn base_encode_scalar(x, at: u32, edit dst: Slice[u8]) -> i64:
pub fn base_whitespace(x: u32) -> bool:
```

## vector.lsrk

SHA-256 `c34048a48be86b695fb114e2f7d3dc3f0c598147befe4b224f17a297e0092523`

```text
from "fields.lsrk" import BasePair
pub fn base_bytes(src: Slice[u8], ops: Slice[u64], edit dst: Slice[u8], edit trace: Slice[u64]) -> i64:
pub fn base_records(src: Slice[u64], ops: Slice[u64], edit dst: Slice[u64], edit trace: Slice[u64]) -> i64:
```

## number.lsrk

SHA-256 `bfacc7314b44df7abadb27c72813257475839c8fba36696371712da2c1560074`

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

## table.lsrk

SHA-256 `59dc63374a7259c14ccacf67f4a3920ae7355d2788279fb4199f419591913aaa`

```text
pub fn base_map64(edit slots: Slice[u64], key: u64, op, value: u32) -> u64:
pub fn base_map_bytes(edit slots: Slice[u64], data: Slice[u8], at, n, op, value: u32) -> u64:
pub fn base_bit(edit words: Slice[u64], id, op: u32) -> u32:
```

## codec.lsrk

SHA-256 `6ee1dfc4ef0bfb280d0450f7986aea5e3e9d4f16520041bb215b471e0755e96f`

```text
pub fn base_hex(s: Slice[u8], edit dst: Slice[u8]) -> i64:
pub fn base_unhex(s: Slice[u8], edit dst: Slice[u8]) -> i64:
pub fn base_encode64(s: Slice[u8], edit dst: Slice[u8]) -> i64:
pub fn base_decode64(s: Slice[u8], edit dst: Slice[u8]) -> i64:
```

## json.lsrk

SHA-256 `1cdad7801f96e7e20d440570ff66ab8e7babac65ee701c3767fb6f7d66044730`

```text
from "fields.lsrk" import BaseJsonStep
from "text.lsrk" import base_validate, base_scalar, base_encode_scalar
from "radix.lsrk" import base_hex4
from "number.lsrk" import base_display
from "pull.lsrk" import base_read_number, base_pull
pub fn base_quote(s: Slice[u8], edit dst: Slice[u8]) -> i64:
pub fn base_accept(s: Slice[u8]) -> bool:
pub fn base_json(s: Slice[u8], edit tape: Slice[u32], edit dst: Slice[u8]) -> i64:
pub fn base_json_pretty(s: Slice[u8], edit tape: Slice[u32], edit dst: Slice[u8]) -> i64:
pub fn base_unquote(s: Slice[u8], start: u32, edit next: Slice[u32], edit dst: Slice[u8]) -> i64:
```

## digest.lsrk

SHA-256 `cd918dac09720eb44aa3b1908ff9f7ed2fc095d8a64ea2445b3819802812bfb8`

```text
pub fn crypto_digest(sha: u32,data: Slice[u8],edit dst: Slice[u8]) -> u32:
pub fn base_sha256(s: Slice[u8], edit dst: Slice[u8]) -> u32:
pub fn base_sha384(s: Slice[u8], edit dst: Slice[u8]) -> u32:
pub fn base_sha512(s: Slice[u8], edit dst: Slice[u8]) -> u32:
```

## radix.lsrk

SHA-256 `d1193e86af5c48dc55f7fa4576c3ce52613eba2e3ed18fd2210115e3f79273d4`

```text
pub fn base_nibble(c: u32) -> u32:
pub fn base_hex_digit(n: u32, upper: bool) -> u8:
pub fn base_hex4(s: Slice[u8], at: u32) -> u32:
pub fn base_padded(x: u64, hex, upper: bool, width, at: u32, edit dst: Slice[u8]) -> i64:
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

## checksum.lsrk

SHA-256 `74e8fd528a477fc9f764e8014199b36aa470b99ad691cfe9b21c1e5cf126cdc1`

```text
pub fn base_fnv64(prior: u64, s: Slice[u8]) -> u64:
pub fn base_crc32(prior: u32, s: Slice[u8], castagnoli: bool) -> u32:
```

## pull.lsrk

SHA-256 `6d08792197af6500f63fb64651ecef451917f33e2292b40236879c1ee4d7c049`

```text
from "text.lsrk" import base_scalar
from "radix.lsrk" import base_hex4
pub fn base_read_number(s: Slice[u8], start: u32, edit state: Slice[u32]) -> u32:
pub fn base_pull(s: Slice[u8], edit state: Slice[u32]) -> u32:
```

## ignore.lsrk

SHA-256 `15e84762643dbc569e186334d8a90a72925142ae123790d683b381355207e74b`

```text
from "radix.lsrk" import base_hex4
pub fn base_ignore(s: Slice[u8], start: u32, edit stack: Slice[u8]) -> i64:
pub fn base_skip_field(s: Slice[u8], edit state: Slice[u32], edit stack: Slice[u8]) -> i64:
```

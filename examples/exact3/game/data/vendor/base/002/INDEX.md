# Base snapshot 002

Copy these files unchanged. Source SHA-256 and public K signatures follow.
The compiler pin is `af0e038d40604495d1dd9d5f1d0fccee0baa4487`. See ../../README.md for status and storage contracts.
Arena vectors require hosted native execution.

## text.lsrk

SHA-256 `bd2ec48f8c864cb320dd677ed9525b14764567256acb38f4e75a8428edd3e5cc`

```text
pub fn base_compare(a, b: Slice[u8]) -> i32:
pub fn base_find(s, needle: Slice[u8], start: u32) -> i64:
pub fn base_split(s: Slice[u8], sep: u8, edit ends: Slice[u32]) -> i64:
pub fn base_ascii(edit s: Slice[u8], upper: bool) -> u32:
pub fn base_scalar(s: Slice[u8], at: u32) -> u64:
pub fn base_validate(s: Slice[u8]) -> u64:
pub fn base_case(s: Slice[u8], upper: bool, edit dst: Slice[u8]) -> i64:
```

## vector.lsrk

SHA-256 `4bc1cec6f0ed0fec3f9cc540939127450a6cee88e1c02e257d0e4522b4b8e807`

```text
pub fn base_bytes(src: Slice[u8], ops: Slice[u64], edit dst: Slice[u8], edit trace: Slice[u64]) -> i64:
pub fn base_records(src: Slice[u64], ops: Slice[u64], edit dst: Slice[u64], edit trace: Slice[u64]) -> i64:
```

## number.lsrk

SHA-256 `499afd8946265a4571ac92f25f6c1a777366941ed7df6123b68c461690ca5aeb`

```text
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

SHA-256 `ec45edd7823ab2090cbabfee2c9a38adefb8c27f1e5ee6e16b327955c3c3d55a`

```text
pub fn base_map64(edit slots: Slice[u64], key: u64, op, value: u32) -> u64:
pub fn base_map_bytes(edit slots: Slice[u64], data: Slice[u8], at, n, op, value: u32) -> u64:
```

## codec.lsrk

SHA-256 `e5926a145972ccad0d7f0d56e65469b86874b6b774c67433e2b31d3ebfd66090`

```text
pub fn base_hex(s: Slice[u8], edit dst: Slice[u8]) -> i64:
pub fn base_unhex(s: Slice[u8], edit dst: Slice[u8]) -> i64:
pub fn base_encode64(s: Slice[u8], edit dst: Slice[u8]) -> i64:
pub fn base_decode64(s: Slice[u8], edit dst: Slice[u8]) -> i64:
```

## json.lsrk

SHA-256 `eca3fa7bb8c7c9fa6fda5bf58887ee20773ec9e69fb56b60e58697b41ae8d6d9`

```text
from "text.lsrk" import base_validate, base_scalar
from "number.lsrk" import base_float, base_digits, base_display
pub fn base_quote(s: Slice[u8], edit dst: Slice[u8]) -> i64:
pub fn base_accept(s: Slice[u8]) -> bool:
pub fn base_json(s: Slice[u8], edit tape: Slice[u32], edit dst: Slice[u8]) -> i64:
```

## digest.lsrk

SHA-256 `9d24c79b130aff81634ff3a956a4be6397d3c815ffb6c8a47b086b5b265facf5`

```text
pub fn base_sha256(s: Slice[u8], edit dst: Slice[u8]) -> u32:
pub fn base_sha512(s: Slice[u8], edit dst: Slice[u8]) -> u32:
```

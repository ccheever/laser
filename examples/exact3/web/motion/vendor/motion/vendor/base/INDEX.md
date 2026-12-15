# Base snapshot 001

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

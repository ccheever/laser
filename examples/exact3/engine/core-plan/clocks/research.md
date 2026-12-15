# Clock port observations

The first slice ran the original private virtual_frame in isolation.
All 26 bit comparisons passed, including unsigned counts beyond i64.
Changing the order to divide first failed the replay. K has i64_to_f64,
so the upper half converts after a sticky right shift and doubles.
No heap is needed for either implementation. Follow up with the in-crate
oracle, integrated adapter and paired measurements before claiming a row.

The format replay exercised 139 private requests, checking exact text,
reservation bytes and relative deadlines. K uses num's civil date and
English names, base snapshot 004 UTF-8 and base/libm's integral and
remainder functions. These are unmodified copies. English relative
reservation models are constant. The scratch model for duration digits
needs at most 22 bytes, including the saturated u64 seconds case.

K now manages a sorted dense slot directory with generation checks.
The first 15-turn trace verified the retained text and width models,
clearing a tag, losing the format, the default format, a change of time
zone offset, due suppression and two timer shapes. A separate K test
exhausts capacity, retries and drops a generation. Rust provides the
backing memory, core transaction, name table and evaluator. The K
effect dispatcher specifies the order of writes to each external target.

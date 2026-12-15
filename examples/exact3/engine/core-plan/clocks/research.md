# Clock port observations

The first slice ran the original private virtual_frame in isolation.
All 26 bit comparisons passed, including unsigned counts beyond i64.
Changing the order to divide first failed the replay. K has i64_to_f64,
so the upper half converts after a sticky right shift and doubles.
No heap is needed for either implementation. Follow up with the in-crate
oracle, integrated adapter and paired measurements before claiming a row.

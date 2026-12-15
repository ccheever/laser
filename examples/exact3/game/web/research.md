# Experimental findings

Stamp admission uses raw bits to keep negative zero. Missing time has one
NaN sentinel because nonfinite stamps clear the pending value. 54 reference
calls include timestamps in supplied and placement tests, both infinities,
seeded raw bits and signed zero. This first check observes only admission.
Measure 500,000 stamp and take calls per sample with one warmup, alternating
order and a checked rolling sum. Both paths use one u64 and no per-call
allocation. Rust may inline. K pays the generated binding call. No shipping
speed conclusion follows.

# Motion

Sampling calls use Rust's exact argument names and order, replacing only
the prefix with gc_sampling_. Use GC_SAMPLING_TEXT for the WGSL suffix.
The math generator and mix tokens live in vendor/math, namespaced on
expansion to keep the root join independent of other math users.

# Scene experiment

The first workload uses one million table numbers modulo 128 from the
LCG in oracle/main.rs after the key comparison. Compare wrapping sums,
alternate first position and discard pair zero. Nanoseconds per batch,
Rust release then K release, on the shared native64 host.

```
788793 1590635
789513 1854231
790385 1858217
789764 1853670
786099 1854301
781101 1857846
793691 1854340
784376 1586028
793610 1857826
```

Median 789513 vs 1854301. The input allocation is 4,000,000 bytes
shared, both kernels use scalar temporaries and zero heap. K includes
one ABI status check per value. Rust may inline. This measures a
boundary cost and gives no integrated replacement evidence. The 10130
mask and key pairs matched, both test functions passed on three arms
and Wasm and Lean approved 12/12 sites. Four mutations failed the tests.
The first driver link found rustc E0514, then E0463 and incompatible
panic strategies. Resolving rustc in the oracle checkout, including
Cargo's nested output directories and using panic=abort fixed the link.

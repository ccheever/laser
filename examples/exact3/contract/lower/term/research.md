# Termination study

The initial workload tests admitted step counts at 0, 65,535, 65,536,
65,537 and u64::MAX and unknown bounds. Compare repeated optimized calls
over the same estimates with identical accumulated results. Alternate
order, report raw paired wall times and process peak RSS. This measures
the predicate and call boundary only. It cannot establish release parity.

[observed] The admission slice passed 62 vectors including the three
reference fixtures. Changing <= to < fails at 65,536. The first driver
link failed with E0463 for contract_lower because the pinned Cargo places
dependencies under build/package/hash/out. Supplying those paths fixed it.

[observed] At 378c10b8 the joined evaluator, coverage counts and panel
walk passed verify --lean (622/1484 sites certified). The remaining sites
keep runtime checks. This is structural evidence only. The VM uses a
private explicit block chain, immutable values and copied branch prefixes.
The Rust tests also exercise four non-formatting fault modes in Pass,
which have corresponding K paths. The ordinary entry selects none.

[observed] The 26 initial plans matched Rust through the native ABI at
1,839 sites, including iteration counts, existence of warnings, both
bounds and 14 coverage pairs. The largest expression fixture used
380,169 u64 cells. It reran from smaller storage after ordinary refusals.
The optimized benchmark first failed in the Apple linker with
"Not an int attribute (Producer: LLVM23.1.5-rust-1.100.1-stable
Reader: LLVM APPLE_1_2100.4.1.1_0)". Passing -C lto=thin to rustc
consumes the bitcode before linking. The paired counts matched.

[observed] Native and Wasm matched 1,853 sites from 30 plans, then
the native replay also passed UTF-16 and a 255-entry branch prefix.
Pilot, sanitizer and release agreed on 83 tests in the initial suite.
The native scratch adapter passed 205 lower tests with 3 ignored, plus
the 12 CLI termination cases with EXACT_ROOT pointing at scratch. The
full CLI run failed in six targets, including the wire snapshots, cost
and a stack overflow. See the final results below for retests.

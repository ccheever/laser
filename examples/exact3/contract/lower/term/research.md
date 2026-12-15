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

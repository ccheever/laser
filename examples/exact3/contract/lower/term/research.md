# Termination study

The initial workload tests admitted step counts at 0, 65,535, 65,536,
65,537 and u64::MAX and unknown bounds. Compare repeated optimized calls
over the same estimates with identical accumulated results. Alternate
order, report raw paired wall times and process peak RSS. This measures
the predicate and call boundary only. It cannot establish release parity.

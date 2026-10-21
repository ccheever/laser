[inferred] Request 3 drops the only root of an object/closure cycle. Request 4
must report an orphaned reference-count cycle, even if root reachability is
zero; the census acceptance result must fail. The report must be complete
(`truncated: false`). Compare with `break_cycle.lsr`, whose explicit detach
must return the census to its baseline. This is an unverified session oracle,
not a failing language assertion or a successful conformance result.

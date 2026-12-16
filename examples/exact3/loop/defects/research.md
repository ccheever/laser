# Experimental defects port

The named baseline is repeated validation of the ordered defect table from
the pinned checkout. Both optimized implementations borrow decoded UTF-8
fields and return the same diagnostic tag. Measure elapsed ns per batch,
alternate order, repeat Rust as a noise control, record peak process RSS
and retain raw samples. Exclude fixture loading and compilation. Neither
validator allocates in the measured loop. No shipping decision follows.

The private directory and graph examples suggest keeping loans explicit and
only committing a prefix after checking capacity. No code was copied from
them. The Unicode scalar and whitespace tables come from base snapshot 007.

[observed] All 84 pinned rows and 96 seeded rows matched on all three
arms. The additional test covers refused bytes and a capacity miss. The
first stock census run in an indexed scratch tree failed the workspace
inventory assertion (oracle/stock-failure.log). The other 49 cases passed.

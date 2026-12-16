## For the lead

The aggregate in oracle/combined.py strips sibling imports and restores only
shared.lsrk and native_result.lsrk. Please also restore imports from
format_properties.lsrk and pass_bindings.lsrk when those siblings are used.
The standalone admission ABI uses flat numeric loans so the current aggregate
can still build. No change to the frozen field order.

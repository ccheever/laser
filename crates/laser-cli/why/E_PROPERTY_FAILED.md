# E_PROPERTY_FAILED

A property failed during `laser run --ghost`. Each property runs in a fresh
test world; later properties and main still run. The run fails overall and
retains the property's trace, including the original trap and clause evidence.
Correct the property or the behavior it checks.

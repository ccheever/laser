## For the lead

The Android crate has no local LEAD-NOTES or published shared module.
The port currently uses GaNotice for the pump's numeric requests,
GaEvent for pending input and GaReading for frame and tick samples.
These are private Android projections in types.lsrk. No upstream types
file has been modified.

For cross-crate ownership the mount boundary needs a shared representation
of Output, including the owned refusal text, WindowTimeout and Reading
variants, plus borrow and release rules for window leases. The hosted
boundary needs a World and observer lifetime protocol with captured state.
The shell boundary needs a wake handle usable from both the UI and frame
threads. Until those boundaries exist the adapter holds the corresponding
Rust resources. The K queue and ring logic does not need those types.

# Frame planning and reporting

Run ./check.sh for the isolated differential, or ../check.sh to
compile the combined renderer. The oracle runs the original depth
operations, shared-depth validation, multisample selection, settled
condition, arena append, draw builder and virtual rectangle. It
also checks compositional laws for the typed adapter decisions.
The 972 depth schedules cover five consecutive load, clear or
absent states with each seed and named-target combination. Each
schedule checks every position. A separate 648 rows cover shared
attachment lifetimes, invalidation and dimension mismatches.

The host lends the result of attachment identity comparisons for
one schedule. K determines the load and store from those flags.
The scratch is 32 stack bytes for a short schedule. Longer schedules
borrow a heap vector with one byte per pass. A stamp holds epochs,
settled bit and target index. The host retains the surface or texture
tag. The adapter lends initialized space for K to fill and retains
the Rust device command list until submission.

The crate's Rust docs include intentionally noncompiling examples.
The facade preserves those API boundaries. The suite's registration
test asks Bun about source paths. It provides no renderer input.

# Worker evidence

The first executable slice ports the kept pool and thread joins. The K pool
owns the live half-open ticket range, pending start, seven-worker cap,
unfinished work count, one-batch fallback, close and rejoin policy. The
native side stores opaque closures at the positions issued by K. Moving a
closure out leaves a hole. A new range starting at zero releases spent slots.
The OS alone arbitrates which thread acquires the queue lock. The K calls
execute under that lock. No lock is held while running user work, dropping
a canceled closure or joining a thread.

The first nine original Rust cases passed in both hosts, including the
thread-local destructor barrier, interrupted close, panic containment,
asking thread taking work from a warming worker, and both start refusals.
A tenth test harvests 387 deterministic batch observations and 16 join
schedules with a blocked thread. The replay compares final counters after
each batch step. It cannot assert a particular OS interleaving. The K-only
guards also exercise interrupted or stale completions and active workers.

All 28 replay tests passed on optimized native, sanitizer native and Pilot.
One first-pass mutation let a successful spawn arrive without a pending
request. A new guard sends both spawn outcomes out of order. The rerun
refused all 40 changes per file. The worker adapter retains native calls,
clock reads, condition variables, panic isolation and conversion into the
Rust error types. No live dependent execution is claimed.

An early combined run saw the newly reserved workers directory before its
checker was installed and stopped with “workers: missing workers/check.sh”.
The group now has a checker. A first mutation parser used an escaped tab
as a delimiter and stopped with a TypeError. The corrected run reads the
tab-separated results and verifies every individual outcome.

## The saved driver cache

The K owner borrows the matching payload only after the size, magic, digest,
key and driver header pass, in that order. It calls the unchanged manifest
SHA-256 and base radix formatter. The diagnostic table follows the debug
names of the ash VkResult values in the lockfile. Unknown codes include
their sign even for the minimum i32. The host performs metadata and
bounded reads from the same handle. K issues a separate one-byte probe at
the exact limit and owns the retry and refusal paths.

The four original Rust cache tests passed on both implementations. Two
supplemental tests captured 437 cases and compared a million seeded
seal/open pairs with the pinned Rust implementation. The native tests
pass a real oversized allocation. The K replay tests its size guard
separately to avoid a 64 MiB literal in the interpreter. It checks every
truncation and one-bit change in a representative envelope, resealed
mismatched headers, digest block edges, result spelling and the complete
refusal bytes. Of the 80 cache mutations two equivalent comparisons
survived. Both initially stopped the check and are recorded in
[the exceptions table](mutation-survivors.tsv). All others were refused.

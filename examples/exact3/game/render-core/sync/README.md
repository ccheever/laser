# Synchronization

The disposable harness calls the original seat Drop implementation,
missed-present guard, pose subscription transition and page scan,
including the run across adjacent 64-bit words. It compares 608
cases and separately exercises misuse. The page descriptor packs
a start in the low half and an exclusive end in the high half.
Each physical page has at most eight words. A dense scan writes
at most 256 runs.

In the adapter the host keeps the seat while the producer callback
runs. The K decision on drop is discard, commit or restore the
previous presentation and force another read. K owns the inline
count transition and leaves unmatched users to the extra list.
Run ./check.sh bench for the isolated page comparison.

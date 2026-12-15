# Session group

CpSession is the exclusive native writer. The K helper receives the
same stores synchronously in the test build. Drop the generated session
to release all of its arenas. Use `./check.sh` here for this group's
differential checks. The unmodified linked Rust plan, core, linker
and contract compiler produce fresh answers each time. See coverage.csv
for which bodies the group has reached.

The owner sends ten u64 message words, UTF-8 bytes and a payload of u64
words. All fields are borrowed only during send. Word 0 on launch is
raw f64 clock bits. The remaining inputs are the presence of a host
column, the admission decision needs_session and the product selection.
After launch, op 1 reads the clock, op 2 advances by the delta in
word 0, and ops 3, 4 and 5 attach, look up and remove a sub-arena.
A slot identity includes generation in the top half. Results use
explicit presence to support any child u32. Status 1 rejects launch
time, 2 rejects a missing column, 3 rejects nonfinite delta and 4
rejects overflow. Status 6 signals capacity and 8 malformed input.

# Sound audit response

The first independent review verified both files.
The adapter still obtains reader and ledger objects from Session and Audio.
K controls the producer state and ordering. The external codec encodes
the command stream.

Run `./check.sh` to compare Rust and adapter transcripts, run three-arm
and Wasm replay, reject the edits in oracle/mutations.tsv and run the
Audio Player tests. Sound has no Rust tests of its own. The observer
now requires all 13 K operations to complete. It bypasses each in turn.
Skipping `snd_open` must change the result or stop the observer. Even a
call that returns the default value is checked for actual execution.

The fresh generated scan rejected 40 edits in encoder.lsrk and eight
in stream.lsrk without timeouts. See oracle/km.tsv for every outcome.
The check uses the updated Session vendor files and compiler pin.
`./check.sh k-only` exercises committed K and vectors without Rust.

## Second audit E and A2 · Initialization and reader identity

test_reused_storage fills all ten state words and six counters with
nonzero values, then initializes with token 42. The test checks the
returned token and every reset word. The last-counter mutation clears
only five slots. It now leaves an observable value in slot 5.

The normal adapter starts with zeroed storage and uses slot zero for
its only reader. Returning a default in place of snd_init or snd_reader
leaves this public transcript unchanged. The check reports both outcomes
explicitly. Separate runs corrupt the last counter or reader token after
the real K call. Those faults must change the answer or stop the observer.

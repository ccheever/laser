# Carrier study

The wake transition takes flags and the state of the queue while locked.
The test enumerates the private Rust methods over all flag combinations,
including the four callback actions exercised by carried_tests.rs. The
oracle compiles those methods verbatim with opaque stand-ins for external
types. It cannot detect a host that invokes a callback before unlocking.
The integrated reentrancy test checks that property.

The paired workload begins a notified pump and arms with every third
turn ready. It includes callback clone and invocation on each post and
excludes the lock. The flag word omits the callback and queue storage.
The Rust Wake size includes the two map headers. These sizes describe
representation, and give no estimate of total heap savings.

The private channel trace uses the Rust implementation from CarrierStarts
through retire. It substitutes an inert process with controllable spawn
failure and exit status. The trace fixes callback order independently
of scheduling. Fourteen streams include duplicate keys, the two highest
ticket bits, old generations, cancelled queued answers, process loss,
and eight seeded sequences. The K replay compares sent and queued counts,
serial, generation, terminal state, action and ordered capabilities after
each event. It uses the cell key as capability for this test. Check real
typed payloads separately at the adapter.

The index adapts the descending bit tests in directory.lsrk to one u64
and the queue takes the double links of layout_graph.lsrk. Branch, leaf
and notice use the same four-word free list. The queue can unlink a
cancelled answer in constant time after lookup. The slot left by a
dequeued answer stays reserved until the actor consumes the answer.
The K backing allocation remains at its high water mark until released.

The startup overlay requests the carrier build and maps link masks, file
observations, engine selection and failure text. The adapter retains the
app path, compiler and worker objects and invokes the Exact3 services.
The UTF-8 validator is the unchanged base 006 text.lsrk. An import keeps
its implementation separate. The message differential generates one
million input triples, including invalid UTF-8 and embedded zeroes. It
compares against Rust string formatting, with literal diagnostics for
the fixed messages. This is weaker than running each actual failed
startup. The full suite also runs the exported K tests on wasm32.

The first isolated pipe run failed at carried_tests.rs line 280 in
stock Rust. The paired rerun in oracle/pipe-initial.txt shows the same
deadline in each arm. Both use the upstream process reader and writer,
unchanged carried_tests.rs and a projected engine type for the ticket
and capability. Six channel cases and one engine input case passed in
each arm. This limited harness does not count as an integrated run.

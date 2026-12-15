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

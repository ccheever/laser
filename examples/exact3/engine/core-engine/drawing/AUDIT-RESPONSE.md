# Drawing audit response

The review confirmed the answers for draw_resources.rs. Its accepted
fault F1 returned a Rust answer after calling K. The four findings
below concern reproducibility, detection, cost and test coverage.
[Coverage](coverage.csv) keeps the confirmed resource file at rung 2.

## F-A • Python 3.9

The owner replay counts set bits with `bin(mask).count("1")`.
The original AttributeError interrupted the suite before the owner
comparisons. The clean Linux checkout runs the owner drivers, bridge
and Cargo integration with the tool and tree paths supplied by the
environment. All 16 Python scripts parsed with 3.9 grammar under
Python 3.12.3. The five owners, hooks, drawing and dependency archives
also built with RUST_TREE and EXACT3_BASE set to a nonexistent path.
The auditor's macOS host and Python 3.9.6 interpreter were unavailable.

## F-B • An adapter that ignores K's answer

[The bridge](oracle/bridge.py) derives nine resource entries from
the generated ledger API and calls to the two K providers. It requires
an exact match with the [control list](oracle/adapter/probe.py). Each
entry must fail the comparison both when skipped and when it runs with
a changed observable result. A state-changing call gets a different
input and still returns its normal status. The other controls change
the result after the ABI status check. The three inspect controls change
the stamp, blocking rank and read count independently.

For each entry the bridge also builds a separate scratch version that
calls K but uses Rust to supply the answer. The register and lookup
controls use a sorted Rust string index. Other controls use the pinned
Resources alongside K to supply observations of the changed state.
The raw comparison stays equal under these substitutions, reproducing
the reviewer's F1. The check requires a mismatch on the real adapter,
so substituting a Rust answer there fails the check. The evidence
records nine skipped entries, eleven alterations and eleven corresponding
shadow controls. The scratch substitutes never enter the product.

## F-C • Ticket and string costs

[CeDrawLedger](retained/ledger.lsrk) uses a hash table with chains of
one-based row numbers. Settlement unlinks an entry and puts its slot
on a free list. Replacing a ticket preserves the old pending count.
Growth rehashes the live rows. The [ledger tests](oracle/ledger_tests.lsrk)
exercise maximum and zero tickets, collisions, reuse, rehash, capacity
boundaries, retries and failure to grow. One million streamed operations
compare stamps, blocking names, read counts and drained wakes with Rust.

Registration retains each page once. K binary searches the retained
arena without a temporary copy. A failed registration is visible to
the caller. An allocation failure can no longer turn a known name into
an unknown one during that search. The [adapter](oracle/adapter/resources.rs)
lends 64 MiB pages and sends a sequence of K chunk ranks for a name
larger than a page. No conversion narrows the aggregate pool byte
length to u32. Individual Plan row indices and K slice lengths still
have finite domains. A growth failure in the K owner returns an error
that the adapter reports by panic. Rust's allocator can abort on OOM.

[The paging differential](oracle/edges.rs) forces eight-byte pages for
one million steps. It includes shared prefixes, duplicate names across
pages, NUL, Unicode and split words. Another million fresh Plans exercise
the provider and name selection. This exercises the paging protocol
without physically allocating a pool larger than 4 GiB.

[The growth probe](oracle/growth.rs) uses bindings without fault
instrumentation. [The baseline](baseline.txt) gives constructor and
operation times separately, including registration of a million extra
bytes. Each row runs one issue and one settlement per ticket followed
by one status call. The test also compares final stamps and wakes.
The 80,000-ticket batch took 16.227 ms through K and 34.131 ms
through Rust here. With an extra million pool bytes, K spent 6.353 ms
on construction and 0.299 ms on 4,001 calls. Rust spent 0.026 ms and
0.365 ms respectively. The reviewer's measurements came from a different
host. The edge scan still grows with the number of dependencies. Inserting
many names in reverse order can move many spans during registration.

## F-D • Duplicate resource implementation

The unused slice implementation and its controls were removed from
the join, saved samples and coverage. The captured resource traces and
counter probes now execute against the retained ledger. The owner is
built from the same implementation for the portable tests and the
native adapter. The named ledger faults cover the seven audit sites
or their new equivalents.

| Review | Check on the live owner |
| --- | --- |
| M1 | Reverse the choice of smallest blocking name |
| M2 | Keep a resource outside the intersection |
| M3 | Reject the last legal stamp |
| M4 | Drop a duplicate ticket's replacement |
| M5 | Stop comparing a name one byte early |
| M6 | Drop the rest of a ticket chain on unlink |
| M7 | Ignore the first candidate when deduplicating |

Six more faults exercise both pending count changes, stamp selection,
wake clearing, bypass and repeated reads. The current [samples](oracle/sweeps)
cover eleven implementation files. Only the changed ledger and payload
were resampled for this audit. Both final samples rejected 40 of 40
with zero timeouts. The surviving changes in other samples are explained
[individually](mutation-survivors.tsv). Each sample keeps its original
compiler pin. Fingerprints for earlier samples were added during this
audit and describe the replay inputs checked here.

## Remaining rows and integration

K now stores failure variants and messages, including the wrong-reply
diagnostic. Tests exercise replacement, empty and embedded-NUL text,
backpressure and the first argument's type. [The list comparison](oracle/lists.rs)
checks one million encoded Canvas lists, including errors and the object
IDs left by partially checked inputs. Rust still supplies the two borrowed
results in draw_records.rs. The drawing wrapper still depends on the
engine evaluator, scene producer and API identity. Both rows stay partial.

[The report](REPORT.md) and [evidence](evidence.json) separate equality
with stock from a successful integration. A matching stock failure is
still a failed test and prevents rung 3. The check compares failure
names, counts, panic diagnostics and compiler errors. It requires a
passing worker, all seven traced motion tests and a failure when the
engine drawing calls are disabled.

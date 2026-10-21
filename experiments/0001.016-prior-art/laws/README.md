# Reactive and replicated law models

[confirmed] ccheever, 2026-10-20: authorized the four prior-art experiments and
fleet execution. This directory implements probe D of
[the frozen plan](../PLAN.md#d-reactive-and-replicated-laws), under
[LLP 0001.016 §4.7](../../../llp/0001.016-prior-art-integration.rfc.md#47-explicit-reactions-and-temporal-observers),
[§4.8](../../../llp/0001.016-prior-art-integration.rfc.md#48-merge-laws-stable-queries-and-completeness),
and [§7](../../../llp/0001.016-prior-art-integration.rfc.md#7-consolidated-experiments-and-acceptance).

[inferred] These Python standard-library models test the proposed distinctions
before a language implementation exists. They substitute a small reaction
library for Lustre/Kind 2 and bitset/set models for Bloom. They do not measure
compiler lowering, real callbacks, networking, product contracts, source-level
rejection, agent ergonomics, WCET, or universal distributed correctness. See
[Lustre research](../../../llp/0003.030-lustre.research.md#bounded-proposed-experiments)
and [Bloom/CALM research](../../../llp/0003.031-bloom-and-calm.research.md#bounded-proposed-experiments)
for the broader proposals and deferred measurements.

Run from this directory with Python 3.9+:

```sh
python3 run.py --output /absolute/existing/new-run-directory/result.json
```

The parent directory must exist. The runner rejects relative output paths and
existing evidence files. Its stdout is a compact JSON summary; the result file
contains exact graph counts, duplicate/pruned successor counts, per-control
counterexamples, progress schedules, source hashes, PID, version, and descriptive
runtime. It launches no child process, uses no sleeps/network, and returns 1 if
any independent model or expected control detection fails. No dependency or
repository gate is installed.

[inferred] The reaction model has two registration slots per generation, two
generations, and two one-shot host operations per generation. Initial state is
absent with zero present steps; present `false` is represented separately.
Completions queue a registration-ID snapshot; a batch drains FIFO with at most
two events. A live generation/open check precedes every invocation. In the
second callback configuration, A closes B inside A's invocation. Reset detaches
old callbacks, initializes a new generation, retains old queue identifiers for
fencing, and preserves pending host-operation retirement. Inactive clocks freeze
the queue and held state; absent events freeze held state. A full queue reports
backpressure; host completion must be retried. No coalescing or loss occurs.

[observed] `reaction.py` implements an immutable transition candidate and a
separately written mutable ordinary host state machine using named registrations,
mailbox records, and retirement sets. All 18 input actions are checked at every
reachable state to a fixed point. Candidate state equality merges only exact
duplicates after oracle agreement. Both callback configurations have handwritten
nontrivial completion outcomes, including false delivery, holding while inactive,
reset, close, late completion, and retirement of all four host operations.
Seven executable broken candidates detect false-as-absent, dropping the first
present step, missing reset, reversed order, stale generation callbacks, closed
callbacks retained by snapshots, and premature host retirement. Their searches
stop at a shortest counterexample and are labelled non-exhaustive.

[inferred] Replication is deliberately split into three separate finite models.
Their combined behavior is not an exhaustively checked protocol:

- The interacting threshold graph has three replicas, four distinct facts,
  union merge, and threshold three. A bitset candidate is compared with a direct
  set oracle on every source-arrival/replica-merge transition. All 4,096 global
  states are reachable. Duplicate arrivals and repeated merges are self loops,
  so arbitrary repetitions introduce no new states. Every below-threshold
  answer is unknown, every witnessed positive remains true, and a named
  communication schedule makes all three replicas return true. Merge algebra
  checks enumerate all 4,096 triples of four-fact subsets. Scalar delivery
  counting and unknown-as-false are executable broken controls.
- Completeness is checked with authoritative epoch membership and fixed
  producer sequence lengths: epoch 0 expects A:1/B:2, epoch 1 expects A:1/C:0.
  The producer payloads are four distinct facts across these epochs. Every
  recipient explores all local delivery/duplicate/seal/adoption schedules to
  a fixed point. Because recipients share no state, their asynchronous product
  is exactly factored: `N³` global states and `3 × E × N²` labelled edges,
  including self loops, from `N` local states and `E` local edges. This product
  is counted without materializing every global edge. Epoch adoption may happen
  independently at each recipient; future/stale envelopes are ignored and need
  redelivery. No completeness-metadata gossip or cross-epoch union is modeled.
  A direct envelope-ledger oracle requires every declared data envelope and
  every current producer seal. Seals before data, omitted expected producers,
  and stale epochs are executable broken controls; an extra stale-epoch trace
  reaches a false definite answer. All three recipients finalize both a true
  threshold/count-three epoch and a false threshold/count-one epoch.
- Administration separately explores locally validated tombstone removals on
  two replicas, exposing a converged state with no administrator. The candidate
  serializes removal through one authority and compares with a direct set
  oracle on every request/sync edge. Both possible first removals complete and
  replicate; the conflicting second removal refuses. An all-refuse control is
  rejected by the explicit acceptance fixture. No failover or stale replica
  authorization contract is claimed.

[inferred] Remaining progress obligations are explicit in JSON. Host work and
callbacks must terminate, enabled queues must drain, backpressured completions
must retry, replicas must receive three distinct facts to answer true, producers
must deliver all data as well as seals after epoch adoption, and the serialized
administration authority must remain available. Failed or malicious producers,
arbitrary churn, partitions that never heal, crash recovery, dynamic sequence
lengths, reclamation, and authority establishment remain outside these models.
No refusal-only or unknown-forever run qualifies as a valid completion fixture.

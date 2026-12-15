# Publication flight

The session lends the seven words of AhFlightState in declaration
order, followed by its last issued sequence number, queued theme,
whole recovery and the two fault switches for eager acknowledgement
and skipped reset. A thirteenth word tracks take attempts until
this turn finishes. Zero denotes Idle. Only the delta encoder touches
the bytes. A successful take lends its result until settlement.

The adapter enters ah_flight_step with an operation number. The
result is a final boolean, a scalar query result or the next effect.
For an effect the adapter forwards the operation and reenters with
its number and the observed completion. The completion contains
the caller sequence or revision session, revision, generation and
whole flag, the presence of roots, pending dialog tail, deferred
invokers and command support, a result code, a detail flag and
the three snapshot identity fields. No sequence comparison,
publication decision or retry takes place in the adapter.

The K owner matches settlement on sequence, revision and generation.
Engine rejection retains the live identity. A valid UI refusal
invalidates caches before contacting the engine. A theme refusal
queues another local whole without contacting the engine. A dialog
tail alone also uses a local settlement identity. A successful
engine acknowledgement retires the loan before applying commands
or flushing deferred invokers.

# Log append and close

K decodes the epoch and first record from the fixed prefix borrowed by
Seg::begun. This loan is internal to a full unit. Rust still slices the
image and owns its backing storage. K computes append ends, allocation
growth, the reserved position after an uncopied group and the record
cutoff when rebuilding a segment.

Close starts by asking whether the group is open. A positive answer
requires cover, barrier and settlement. After either path it asks the
stream for a floor, then orders write, barrier and publication if one
was supplied. K consumes one reply per effect. The adapter preserves
the error and the floor bytes. It never advances the published end
after a failed barrier. The oracle extracts the original close method
and runs it against a recording stream. Failure prefixes are injected
into the resulting operation traces.

Rust retains web Group encoding and replay, image allocation and copy,
repair vectors, file and stream identity, floor payloads and the
remaining methods. The combined build checks K declarations. The
integrated group uses the Rust web stream.

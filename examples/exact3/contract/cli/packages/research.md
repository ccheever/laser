# Package declaration study

## Type predicates

[observed] The two loops in declaration/json.rs disagree on trimming.
An option whose payload begins with a space is trimmed again by
json_holds. is_json strips wrappers without another trim and tolerates
a missing closing bracket on an option. A held enum accepts an empty
member even though declaration.rs rejects one in a top-level enum.
The input table includes all strings from both inline tests, extra
boundary inputs, non-string Values and Unicode whitespace. The Rust
harness obtains both answers from the original private functions.

[inferred] Keep two cursors into one validated loan to avoid a call
stack per nested option. The lead's vendor/base text supplies Unicode
scalar boundaries and the whitespace table. The Rust adapter lends
an empty slice for a non-string value. K produces the same answer for
the empty slice. The vector comparison and the mutation sample are
separate because a build certificate alone cannot distinguish the two
grammars. See LLP 0037, Results and decisions.

The baseline runs the committed inputs 10,000 times per arm. Each
process calls both predicates per input and returns a checksum.
The harness and the private Rust reference use rustc -O. K uses a
release library through generated bindings. Five pairs alternate
order. Record elapsed nanoseconds inside the loop and the child
process peak RSS from getrusage. RSS includes process startup and
input storage. It cannot isolate allocations by a predicate.

[observed] All five optimized pairs in baseline.json agreed on checksum
640000. Median elapsed time was 33.2 ms in Rust and 97.4 ms in K.
Median child ru_maxrss was 10752 KiB for both. Startup and shared load
make these numbers unsuitable for a performance decision. Rust already
has a str, while the K byte boundary validates each input. Neither
predicate needs heap allocation.

## Permissions

[observed] The reader borrows the modules group's store, JSON parse and
decoded-key sort in the build join. A sorted map of targets deduplicates
target names. Two reusable lists hold the path and next outgoing edge.
The diagnostic builder prints the suffix starting at the first matching
permission. A self-edge is skipped, including in an otherwise cyclic
graph. Repeated names use the first declaration. The Rust adapter
transports an already decoded Value slice as JSON bytes. Rust owns that
extra serialization. K owns the second parse and the entire traversal.

[observed] A mutation accepting every node tag survived on malformed
names without a reachable cycle. The additional false-name input points
to a permission granting the empty string. This distinguishes a false
name from the valid empty string. No independent review was run.

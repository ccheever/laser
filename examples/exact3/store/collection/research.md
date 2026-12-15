# Collection port study

## Prefix baseline

Model fixtures supply collection IDs, supplemented with boundaries and 48 seeded
draws. All 59 distinct outputs match on three native arms and Wasm. Changing
the family tag fails. The store subset uses the original manifests, tests and
versions. The root workspace failed offline with `can't checkout from
https://github.com/expo/ibex3: you are in the offline mode`. Cargo fetch in
the subset supplied missing hashlink 0.12.3 and nix 0.31.4 once.

[Raw pairs](oracle/baseline.txt) measure a million prefixes per arm with
matching checksum. K took 3.53–3.87 ms versus 3.03–3.31 ms for Rust. Both
use six stack bytes for output. Combined peak RSS was 2,048,000 bytes.
This includes the generated K boundary and does not isolate allocator costs.
A path error in the first bench build (`couldn't read .../native/col.rs`)
was fixed before measuring. No integrated timing or parity claim.

The examples illustrate reservation before mutation, ticket lifetimes and
dual indexes. No original example was modified. Vendor contains unchanged
API K sources and base snapshot 002 text and SHA implementations.

## Keys and checkpoint

The scratch overlay links generated bindings from a separate crate to retain
the collection crate's unsafe-code prohibition. It replaces checkpoint.rs,
including retry receipt, promotion, rank, durable state validation and hash.
It forwards family, source, order prefix and layout keys. Rust still supplies
Row::write from collection-api, collects wire bytes in one Vec and projects
the declaration to tag arrays. This can raise peak storage from one row to
one page. Base 002 SHA-256 hashes rows. The unchanged collection-api digest
feed handles declaration parts without another concatenation. No SHA runs
in the adapter. The portable tests include one vendor self-test.

The first integrated run passed 313 collection and 16 dependent tests, with
18 and 1 ignored upstream. Differential coverage is smaller. The 275 vectors
use the pinned private module, fixture IDs, reload page sequences, corruption,
rank and ID boundaries. All 14 mutants failed. The initial generated loop
had an extra angle bracket (`K line 808: missing expression`), now fixed.
Other engine bodies still run in Rust. No test file has full K coverage yet.

## Interval ownership

ColSpans uses the native owner ABI, a byte arena and sorted index arena.
It searches by prefix and upper cut. Touching intervals coalesce, but
touching alone does not count as intersection. On failed growth it rolls
back the unpublished byte suffix. The generated session frees both arenas
on discard. The original creates and removes ordered map entries. Here
superseded endpoint bytes live until batch drop, and insertion can move
the suffix. These costs are unmeasured. 128 seeded operations over the
marks fixture cuts match, including the embedded zero. Three endpoint
mutations fail. Native integration passed both suites. Wasm arena emission
failed with `use of undeclared identifier 'LaserArena'`. The standalone
portable runner deliberately excludes this owner. No 32-bit owner claim.

## Window and metadata

The window trimmer uses a shrinking right edge to find the largest
contiguous visible suggestion. It reports row overflow before byte
overflow, then spends optional overscan in the velocity direction.
The adapter copies two usize arrays to u64. Private pure reference
functions are compiled verbatim from the pin in a scratch example.
The corpus now includes 16 trim cases, malformed page and origin heads,
catalog tags, generation numbers and cover states. 683 vectors passed,
including the span sequence. 25 mutations failed. Checks include no
complete host transaction translated to K yet.

## Page spaces

The store adapter asks K to classify ranges before visiting them and
feeds each retired key length to the K slice budget. K decides stop,
oversize, cursor put, job delete and fallback prefix length. Empty and
nonempty jobs in space zero and a named space cover 140 cases, including
delete-only fallback, exact budgets and 1,001 offered keys. The log is
the reload fixture store. K does not yet own the shown-space cell,
visitor's logical key projection or batch construction. Rust still
selects the two ranges. A failed assertion locating the LEAD constant
in the private oracle generator was corrected to match its visibility.

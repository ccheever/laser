# Pages experiment

The [root baseline](oracle/baseline.txt) compares 300,000 calls per arm,
alternating order over 11 pairs, with equal checksums. Both operations
borrow the same 12 strings, allocate zero heap bytes and retain zero bytes.
The K call includes the generated safe binding. Shared-host scheduling
noise dominates these samples. No parity inference. A separate million
cases mix arbitrary bytes and ASCII identifiers with lengths 0 through 63.
The standalone oracle extracts the original private function verbatim
because web exposes no public root predicate. The initial log parser
expected a LEAN banner on stdout and failed with AttributeError on a
missing match. Counts now come from verify JSON.

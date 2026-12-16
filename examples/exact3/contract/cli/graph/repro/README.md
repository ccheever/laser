# Graph reproductions

Run `"$LASER" check repro/NAME.lsrk` on each file separately.
The row_prefix and arena_rows programs isolate missing row operations.
The former asks for an empty record prefix. The latter asks for a
borrowed row slice from an arena.

The other seven files describe inputs for missing providers. They
are fixtures, independent of the compiler issues above. Each exports
one function. Supply an initialized buffer, with false to copy the
input or true to copy the expected observation. A negative length
means the buffer was too small. The examples cannot execute the
absent provider themselves and earn no coverage.

* sources needs a sibling helper.contract with `fn tag() -> number = 1`.
* data requires an actual TypeScript import despite comment delimiters
  inside string literals.
* load reads the malformed exact.json as a declaration at a use site.
* static_data needs one.md containing the four bytes `text`.
* tail needs an existing assets/star.svg and the design fold.
* dataset uses the captured bump event. Compare the route row as
  a map of strings.
* locals requires the checker to diagnose a local shadowing state.

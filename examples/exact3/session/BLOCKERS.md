# Session lead blockers

## Rust integration

The first adapter run hit the Linux socket path length bound. See
checks/oracle/first-run.json. Using a short private TMPDIR under the
parent of CARGO_TARGET_DIR and prebuilding exact-cli with Cargo offline
eliminated those errors. That rerun is in checks/oracle/short-path-run.json.
The Rust fixture corpus still fails without the adapter. Keep the tests,
fixture bytes, dependency versions and expected values unchanged. The
brief excludes installing the missing playwright-core module.

## Friction

* In session/src/request_json.rs the decimal scanner has three runs of
  digits and then traverses the coefficient. I wanted to write the same
  loops in K and keep the range from the first digit to the exponent.
  To reproduce with the checked-in graph, in checks/body.lsrk replace
  all three occurrences of `i=ses_end_digits(s:, start: i)` with
  `while i<s.len and ses_digit(s[i]): i+=1`. Remove ses_end_digits and
  replace the digits binding, loop and byte read by
  `for j in first..<end:` and `let ch=s[j]`. Run ./check.sh k-only.
  The original native build on 2f0700f0c gave

      Lean certify gate failed on `session` (312 residual site(s)): ses_decimal (function 23) failed Lean cutpoint check, ses_read (function 26) failed Lean cutpoint check, ses_body_parse (function 32) failed Lean cutpoint check, ses_parse_expected (function 33) failed Lean cutpoint check, ses_matches_request (function 35) failed Lean cutpoint check

  I used the scanner helper and iterated over
  `s.tail(first).take(end-first)`. I would like an unproved bound
  to retain its dynamic check with the exact loop location.
* The table-law replay for session/src/test_faults_tests.rs wanted a
  direct literal receiver. This is the shape the compiler rejected.

      pub fn prefix(n: u32) -> u32:
          let name=b"source/0/item".take(n)
          return name.len

  The diagnostic was `[LSR0107] unsupported call target in K`.
  Binding `let raw=b"source/0/item"` and taking `raw.take(n)` works.
* Fixed integer projection records can cross named modules. A Rust
  binding still needs scalar and slice arguments. The entry points
  publish tags and checked byte prefixes. The decoded tree and parser
  can stay private behind that boundary. Exposing a checked record
  through the generated ABI would remove some packet glue.

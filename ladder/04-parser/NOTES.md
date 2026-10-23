# Parser rung: notes after authoring

Program-level findings about the Laser arm that are not compiler findings.
They came from reviews whose subject was something else and are recorded
here so a later rung can turn them into withheld fixtures for both arms.

- 2026-10-23, Sol reviewing Build 3 (which used a copy of this arm as its
  benchmark harness): in `lexer.lsr`'s unknown-escape branch, the diagnostic
  for `"\é"` is built from the first byte of `é` alone, so the UTF-8
  conversion traps instead of producing `syntax-bad-escape`; the template
  escape diagnostic next to it slices the whole scalar. Not checked against
  the Rust arm.
- Same review: the lexer's non-finite check runs only for numbers with an
  exponent, so a 400-digit integer literal becomes infinity and tokenizes;
  the exponent form is refused. Not checked against the Rust arm.

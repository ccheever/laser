# Proof emitter experiment

The first slice measures the literal projection separately from parsing.
The oracle compiles the original function text extracted from lean.rs.
It includes filenames from shared_derives, all ASCII bytes, multibyte
text, a seeded corpus and capacity checks. This gives early feedback
while Cargo builds. It cannot replace a crate-linked comparison.

The writer scans twice after base_validate so capacity refusal leaves
the loan untouched. No heap storage is needed inside cli_string.
The caller provides up to four bytes per input byte plus delimiters.
Snapshot 006 supplies UTF-8 validation unchanged. The directory and
layout graph examples provided ownership patterns. No code copied from
them. See LLP 0041.004 for portable index widths and LLP 0037 for why
cursor and capacity checks remain explicit.

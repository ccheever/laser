## For the lead

In shared/captures.lsrk change the digest length check from
`if mode==1 and count!=64: return false` to
`if mode==1 and count!=32: return false` for corpus captures.
captures.rs uses the first 16 SHA-256 bytes as 32 lowercase hex digits.
Update the corresponding shared test. This group uses a flat LcCapture
index with 32-byte spans at the ABI until the shared helper accepts them.

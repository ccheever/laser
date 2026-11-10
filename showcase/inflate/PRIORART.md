# Verified DEFLATE prior-art check — 2026-11-10 UTC

[inferred] **Verified DEFLATE/zlib decoders already exist. I found no demonstrated
functionally verified decoder within 1.10× of libdeflate across comparable
corpus cells.** This is a bounded literature/source check, not a proof of
nonexistence. In particular, a novelty claim about the *first verified DEFLATE
decoder* would be false. The possible novelty is the speed, exact strictness
boundary, and theorem about an Arm64 image.

[observed] The primary pages below were fetched during this lane. SHA-256,
URL and UTC fetch receipts are in
[priorart-fetch.json](bench/recorded/priorart-fetch.json); copies remain under
`_src/a0/priorart/`. No external proof/build was replayed. “Proved” below
describes the published theorem/source, not a fresh certification by this lane.

| Work | What is actually verified / scope | Speed evidence located |
|---|---|---|
| [observed] Senjak & Hofmann, **An implementation of Deflate in Coq** (FM 2016), [paper](https://arxiv.org/html/1609.01220) | Formal RFC 1951 grammar, canonical prefix codes, compressor/decompressor inverse results, extracted decoder and verified backreference resolver. Gzip header/checksum used for interoperability are outside the verification. | Appendix A reports Canterbury on i7-4770: `alice29.txt` 152,089 bytes takes **5m13.108s** for full decompression; `kennedy.xls` takes **44m12.826s**. Faster experimental backreference resolvers are explicitly unverified. This does not approach the named speed bar. |
| [observed] **lean-zip**, Lean 4, [project](https://github.com/kim-em/lean-zip), source tree `2f7a63f38195bc667a926881b55d10c9f8a88eeb` | Beyond round trips: [`InflateCorrect.lean`](https://github.com/kim-em/lean-zip/blob/2f7a63f38195bc667a926881b55d10c9f8a88eeb/Zip/Spec/InflateCorrect.lean) has `inflate_correct`, successful native reference decode implies agreement with the bitstream specification. Fast exact-size paths are proved equivalent to the reference; zlib framing and Adler proofs also exist. Source/runtime/C compilation are distinct from an Arm64-word theorem. | The [README](https://github.com/kim-em/lean-zip/blob/master/README.md) reports decode roughly **2.5× slower than libdeflate**. The [benchmark project](https://github.com/kim-em/lean-zip-benchmark#decoding-decode-density) explicitly measures identical fixed-encoder streams with known exact output size and uses the verified fast path. These are the author's Linux results, not rerun Studio A numbers. |
| [observed] **verified-tiff**, Verus/Rust, source tree `9a6464383f96f48789d5c3d7e28ab5a95ae9a2b2`, [codec document](https://github.com/JD-P/verified-tiff/blob/9a6464383f96f48789d5c3d7e28ab5a95ae9a2b2/docs/deflate.md) and [decoder source](https://github.com/JD-P/verified-tiff/blob/9a6464383f96f48789d5c3d7e28ab5a95ae9a2b2/src/deflate.rs) | Executable bounded zlib state machine refines a mathematical byte-history model, with a circular 32 KiB suffix, overlaps, dynamic/fixed/stored blocks, header/window/Adler checks, exact segment extent and resource quotas. Includes successful-acceptance equivalence and buffer framing, not merely round trips. TIFF/limit conventions restrict the accepted profile. | The [README](https://github.com/JD-P/verified-tiff#full-benchmark) reports **7.195 ms vs 1.230 ms (5.85×)** for native RGB-DEFLATE TIFF reading and **3.595 vs 0.4524 ms (7.95×)** for grayscale, against libtiff. These are whole-image x86-64 results, **not** a direct libdeflate comparison or Arm64 kernel measurement. |
| [observed] **QuickProof / genproof zlib**, Rocq/VST/CompCert, [overview and limits](https://www.genproof.com/quickproof/proofs/zlib), [RFC decoder property](https://www.genproof.com/quickproof/proofs/zlib/x-inflate-decode) | Publishes 62 C-spec theorems for edited zlib 1.3.2, x86_64 LP64. `x_inflate_decode` covers streams from an RFC-based reference encoder: all block kinds, arbitrary literals/matches/valid code lengths, up to 256 KiB data / 512 KiB stream. Other specs cover invalid inputs and API/state properties. This is substantive C-code verification. | No libdeflate comparison was located. Default zlib lineage alone does not establish libdeflate-class speed. Termination is excluded; the VST adequacy instance for its environment is not yet instantiated; edited-code equivalence is differential-tested, not proved. Different-compiler binaries and Arm64 are outside these theorems. |

[observed] The [lean-zip fast-loop issue](https://github.com/kim-em/lean-zip/issues/2799)
documents both directions of exact-size equivalence (`inflateSized_agrees`),
production ZIP/gzip integration, and a measured **5.95%** Silesia improvement.
Thus its fast loop should not be dismissed as an unverified spike merely because
the source retains that historical heading. This does not erase its reported
remaining gap to libdeflate.

[observed] **A Deflate-like compressor in HOL** (Chalmers thesis, 2022,
[primary PDF](https://odr.chalmers.se/server/api/core/bitstreams/6308a5d9-23e0-4b38-bb2c-7f8f28bc9803/content))
uses HOL4/CakeML. Its own §§6.2–6.3 say the implementation lacks the intended
proofs and is not RFC-compatible: it omits cross-block/recursive backreferences
and changes bit/block layout. Table/experimental binaries therefore do not
constitute a verified RFC 1951 decoder at the requested speed. The verified
compiler alone is not an algorithm-correctness theorem.

[observed] Targeted searches covered Coq/Rocq, Lean, Isabelle/HOL, HOL4, F*,
Dafny and Verus, plus “verified DEFLATE libdeflate speed.” They found the above
and component work. The [EverParse project description](https://project-everest.github.io/everparse/)
lists verified format parsers, TLS/QUIC/CBOR work, not a demonstrated DEFLATE
entropy/LZ decoder. The [Dafny QOI paper](https://profs.info.uaic.ro/stefan.ciobaca/dafny-qoi-ifm2024.pdf)
verifies a different image format and cites the Coq DEFLATE work. Neither is
evidence of another DEFLATE-speed result. Isabelle Huffman optimality work is
also not a complete DEFLATE decoder.

[inferred] Before a novelty claim, commission a fresh proof audit of these
actual theorem boundaries and a same-machine comparison if needed. S0 supports
the narrower statement **“no qualifying speed result located”**, while supplying
existing declarative-code and acceptance-model prior art that a later spec
author should read. It does not authorize a proof or a product migration.

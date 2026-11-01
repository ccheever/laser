# Proved laid-out dscan image

<!-- @ref LLP 0002.003.001#718-the-laid-out-dscan-image-proved — the proved measured v2 layout supersedes the unproved handoff. -->

[observed] `lexer-image.words` contains the complete 5,948-word measured v2
image, including its pool and padding. `lexer-image.json` independently
serializes the same image and metadata. The canonical source is
[`Layout.Dscan.SliceG.words`](../../../../../validator-layout/Layout/Dscan/SliceG/Words.lean)
and its literal block map; the alias `Layout.Dscan.layoutImage` is structurally
pinned to `Candidate.image ⟨SliceG.words, SliceG.map⟩`.

[observed] [`Proved.lean`](../../../../../validator-layout/Layout/Dscan/Proved.lean)
proves the universal checker headline and the closed v2 image refinement.
The [`Integration/`](../../../../../validator-layout/Layout/Dscan/Integration/NOTES.md)
modules pin both statements, the whole word list and metadata, audit axioms
and admissions, and generate the literal receipt after bounded kernel replay.
`S6Final.layout_source_refines` composes this image with S6. Select with
`laser audit layout` or `ARM_D_IMAGE=layout`.

[observed] The proved constant, this exported payload and the measured
`dscan-layout2` symbol extent all have LE SHA-256
`90dbcda6de4ebf31b495964b1a0d35b2648b004b6da03bbf8305309ed2c3783b`.
The words file itself has SHA-256
`1f16f03bffc66c142300b1e9a8188cef184c94871cd3141fd47d2807b1e1ce9e`.
The measured executable has SHA-256
`6ec55c74d0f9c6bacefd40eb0e111a1354f8956a04053ad8fbe97190d4c62bf8`.
It measured **0.809–0.835× arm (c)** on Studio A
([v2 record](../../../bench/recorded/2026-11-01-studio-a-layout3.md#v2-the-checker-compatible-re-plan)).
The integration notes give the exact symbol binding and commands; no new
measurement is included. The old [`dscan-layout-unproved/`](../dscan-layout-unproved/README.md)
files remain as history.

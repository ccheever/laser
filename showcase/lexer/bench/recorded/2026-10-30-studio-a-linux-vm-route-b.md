# Linux Arm64 run of all ten proved images (lima VM on Studio A, 2026-10-30)

**Status:** Recorded measurement
**Author:** orchestrating agent (Claude Opus 5.5)
**Date:** 2026-10-30 UTC

[observed] This extends the
[2026-10-26 Linux record](2026-10-26-studio-a-linux-vm-s5.md), which covered
the five S3/S4 images, to the five route-(b) images: `inline`, `promote`,
`clean`, `tune` and `shape`.

[observed] **The machine.** The VM is the same lima VM `s5` (lima 2.2.1,
`vz`, 8 vCPU, 16 GiB) running Ubuntu, `Linux 7.0.0-34-generic aarch64`, on
Studio A. It was started for this run and stopped afterwards
(`vm-run2.sh`).

[observed] **The binaries.** Static `aarch64-unknown-linux-musl` builds,
cross-built on Studio B from commit `b96b2e40` with the
[arm-d README](../../arm-d/README.md#linux-arm64) loop
(`-C target-cpu=native -C linker=rust-lld`). The six binaries that the
2026-10-26 record also ran are byte-identical to its builds. All eleven
matched their `SHA256SUMS` on Studio A:

    3840fa727d5aecfd15c1378e3734355b803276cb328454c197f438917120da72  arm-b
    c8fbd5e8d945f87c3890a3f429a11be3aaac07fd6ad7af735d90f6edc3bf2bc6  arm-d-s3
    5a521e35927a5594895d828f4d5762206dfeb0d7674401124b8b651c1917b4a2  arm-d-s4homes
    a0057f0ad6120af8370b9362c8204a82a7be3d35d3b221e172b6769a7dbe5b3f  arm-d-s4lite
    aa9b6c285429db3e85ec73759efc2cd9b78e8c81e80314cf85d3afea287cf2ad  arm-d-s4recipe
    bec2fb35451f35e403a32821a274099d4f3429b58b9ca35947945ff9c44ad559  arm-d-s4v2
    ebd8faa39a8b84373e8c2de0020b3a003826db541ec335f5c801c3436727b6c1  arm-d-inline
    fa8ab66571296663f05534a1e3e3e7e88881c64f01cbf7bfaf9649aeee4cfe9c  arm-d-promote
    88dc810de4eb8c27fe84a8f43deb4466e1f8e349084af5fb2155eb941ca0cd32  arm-d-clean
    3fab304877bb317f2b1f8e30e6d8e6203e91ff5c28291d0cc52ae958bec1d312  arm-d-tune
    d1cc3a0d241197d8ab83f5ef3b3cf0664b1ad43d0f2d7d2c1d38ac9905967472  arm-d-shape

[observed] **Conformance** (`sh showcase/lexer/arm-d/linux-check.sh` at
`b96b2e40`, SHA-256 `3353335e…3c3a`, 2026-10-30T16:05:56Z–16:08:42Z). It
ran twice: once on the 310 dev files, and once on a bundle whose `dev/`
held the 310 held-out files instead (the script's message still says
"dev inputs"). Each run reported "10 images, 310 dev inputs, 32 goldens,
3420 span comparisons, 0 failures".

Each image passed its ELF file and loaded-extent equality check against
`/proc/self/exe`, and the 32 projected goldens. The five new images'
checked image hashes are each image's pinned words:

| Image | Image SHA-256 |
|---|---|
| inline | `891e7d97…084c` |
| promote | `a9fd84d5…159a` |
| clean | `99cc5f2f…ce2c` |
| tune | `1d99836c…428b` |
| shape | `19a107f4…3480` |

Arm (b)'s projections matched every golden before it was used as the span
oracle.

[observed] **Register scan.** `python3 showcase/lexer/arm-d/scan_registers.py`
at `b96b2e40` decodes every code word of all ten images. It finds no access
to x18, x29 or SP, and no write to x6. Route (b) introduced two instruction
forms that the scanner now decodes: register-offset loads and stores (93 in
`tune` and in `shape`) and logical immediates (4 in `shape`).

[observed] **Timing** (`vm-bench2.sh`, 2026-10-30T16:08:42Z–16:09:21Z).
Guest load was 0.89–0.97. Studio A's host load was 4.1–4.5, so the host was
**not quiet**. The run interleaved nine rounds of
`--bench <input> --iters 51 --warmup 5` over seven arms and two inputs. All
126 runs consumed every byte, with 0 refusals. Raw rows are in
[2026-10-30-studio-a-linux-vm-route-b.tsv](2026-10-30-studio-a-linux-vm-route-b.tsv)
(round, input, arm, guest load, harness JSON). Times are the median of nine
round medians, in ms:

| Arm | dev-accepted.cat | × arm (b) | heldout-accepted.cat | × arm (b) |
|---|---:|---:|---:|---:|
| arm (b) | 1.636 | 1.00 | 1.152 | 1.00 |
| V2 | 8.806 | 5.38 | 6.280 | 5.45 |
| inline | 7.788 | 4.76 | 5.588 | 4.85 |
| promote | 6.846 | 4.18 | 4.941 | 4.29 |
| clean | 5.653 | 3.46 | 4.075 | 3.54 |
| tune | 4.901 | 3.00 | 3.466 | 3.01 |
| **shape** | **4.323** | **2.64** | **3.105** | **2.70** |

[inferred] The ratio of `shape` to arm (b) matches macOS
([2026-10-30 record](2026-10-30-studio-a-shape-vs-b.md): 2.61–2.65×).
V2's ratio, 5.38–5.45×, is close to the 5.30× of 2026-10-26. Absolute times
are about 12–16% higher than in that record, in line with the busier host.
Arm (c) still has no Linux build.

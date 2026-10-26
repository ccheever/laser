# S5 Linux Arm64 run (lima VM on Studio A, 2026-10-26)

[observed] **The machine.** A lima 2.2.1 VM (`vz`, 8 vCPU, 16 GiB) ran
Ubuntu, `Linux 7.0.0-34-generic aarch64`, on Studio A. ccheever chose the VM
on 2026-10-26.

[observed] **The binaries.** They are static `aarch64-unknown-linux-musl`
builds, cross-built on Studio B with
`-C target-cpu=native -C linker=rust-lld`. They come from lane sc-s5elf
after review fix round 1 (commit 44254e47: page-rounded `PT_LOAD` checks).
Each was copied with its `SHA256SUMS`, and all six matched on Studio A:

    3840fa727d5aecfd15c1378e3734355b803276cb328454c197f438917120da72  arm-b
    c8fbd5e8d945f87c3890a3f429a11be3aaac07fd6ad7af735d90f6edc3bf2bc6  arm-d-s3
    5a521e35927a5594895d828f4d5762206dfeb0d7674401124b8b651c1917b4a2  arm-d-s4homes
    a0057f0ad6120af8370b9362c8204a82a7be3d35d3b221e172b6769a7dbe5b3f  arm-d-s4lite
    aa9b6c285429db3e85ec73759efc2cd9b78e8c81e80314cf85d3afea287cf2ad  arm-d-s4recipe
    bec2fb35451f35e403a32821a274099d4f3429b58b9ca35947945ff9c44ad559  arm-d-s4v2

[observed] **Conformance** (`sh showcase/lexer/arm-d/linux-check.sh`,
2026-10-26T21:18:40Z–21:19:55Z). The script ran twice: once on the 310 dev
files, and once on a bundle whose `dev/` held the 310 held-out files instead.
Each run reported "5 images, 310 dev inputs, 32 goldens, 1710 span
comparisons, 0 failures". Each image passed its ELF file and loaded-extent
equality check against `/proc/self/exe`, and the 32 projected goldens.
Arm (b)'s projections matched every golden before it was used as the span
oracle.

[observed] The pre-fix binaries (commit 28782118) gave the same results at
20:27–20:28Z. Their timings were within 0.6% of those below.

[observed] **Timing** (`vm-bench.sh`, 2026-10-26T21:19:55Z–21:21:22Z,
Studio A host load 1.3–1.4). The run interleaved nine rounds of
`--bench <input> --iters 51 --warmup 5`, over six arms and two inputs. All
108 runs consumed every byte, with 0 refusals. Raw rows are in the `.tsv`
next to this file: round, input, arm, guest load, harness JSON. Times are the
median of round medians, in ms:

| Arm | dev-accepted.cat | heldout-accepted.cat | held-out × arm (b) |
|---|---:|---:|---:|
| arm (b) | 1.451 | 1.031 | 1.00 |
| S3 | 29.700 | 21.222 | 20.59 |
| homes | 22.894 | 16.248 | 15.76 |
| recipe | 18.111 | 12.873 | 12.49 |
| V2-lite | 14.761 | 10.536 | 10.22 |
| V2 | 7.596 | 5.464 | 5.30 |

[inferred] These are within about 1% of the macOS records (rec4, rec5). The
artifact's speed does not depend on the OS: it makes no system calls, and the
harness around it is the same. Arm (c) has no Linux build, because it needs
a C cross toolchain.

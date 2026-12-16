# Isolated group measurements on compiler update 5

Compiler 91ed8193 and rustc 1.100.1. The workload suffixes give the
corpus size where a single timed invocation covers a batch of cases.
The times are marginal medians per invocation. Intervals use the paired
median K change against the first Rust arm. The control column compares
two executions of Rust. Memory is requested bytes and allocation count,
including reallocations, per timed invocation. Fractional values average
the allocator probe over several invocations. Each fixture uses the same
inputs and flags as its original study. See each group’s research notes
for input construction, setup exclusions and adoption decisions.

## Lead

[Paired samples and allocation traces](oracle/bench-update5-lead.txt)

| Workload | Rust ns | K adapter ns | Change | Paired 95% interval | Control | Rust bytes / allocations | K bytes / allocations |
|---|---:|---:|---:|---:|---:|---:|---:|
| mixed-url-admission | 26.0 | 134.3 | +406.32% | +382.23 to +427.18% | +5.07% | 6.875 / 0.75 | 51.375 / 3 |
| frame-find-64 | 11.6 | 19.1 | +66.53% | +57.98 to +79.30% | +1.08% | 0 / 0 | 0 / 0 |
| diagnostics-24 | 2,361.7 | 18,219.7 | +606.80% | +529.42 to +699.96% | -0.57% | 7,798 / 78 | 57,242 / 395 |
| literals-8 | 860.0 | 1,475.2 | +78.98% | +57.69 to +81.34% | -0.28% | 1,044 / 30 | 2,501 / 8 |
| shadows-8 | 1,263.0 | 5,730.8 | +355.53% | +351.51 to +358.65% | -0.51% | 2,587 / 27 | 10,001 / 103 |
| strings-8 | 969.7 | 5,240.9 | +438.95% | +405.01 to +444.09% | -0.67% | 2,932 / 16 | 8,300 / 94 |
| placeholders-5 | 1,646.2 | 6,731.8 | +308.94% | +280.19 to +317.60% | +0.37% | 2,703 / 61 | 27,400 / 151 |
| checker-actions-32 | 46,699.9 | 65,540.4 | +40.06% | +38.32 to +46.59% | -1.64% | 166,300 / 1,732 | 211,060 / 2,039 |
| wide-128 | 59,401.0 | 83,938.8 | +40.72% | +38.55 to +43.95% | -0.97% | 118,052 / 1,505 | 156,318 / 1,550 |
| field-129 | 6,872.4 | 7,122.4 | +3.76% | +3.38 to +6.25% | -0.15% | 0 / 0 | 0 / 0 |

frame setup Rust allocations 65 bytes 4412, K adapter allocations 10 bytes 3660.

## Algebra

[Paired samples and allocation traces](oracle/bench-update5-algebra.txt)

| Workload | Rust ns | K adapter ns | Change | Paired 95% interval | Control | Rust bytes / allocations | K bytes / allocations |
|---|---:|---:|---:|---:|---:|---:|---:|
| list-and-roster | 205.3 | 769.2 | +337.02% | +234.83 to +369.83% | -6.70% | 159.25 / 7.25 | 1,149.75 / 28.75 |
| depth-and-bounds | 27.2 | 319.4 | +1071.82% | +986.44 to +1209.54% | -0.08% | 0 / 0 | 1,293 / 10.5 |
| checker-actions-32 | 48,843.1 | 54,670.6 | +18.52% | +7.49 to +45.25% | -0.96% | 166,300 / 1,732 | 196,976 / 2,469 |

## Events

[Paired samples and allocation traces](oracle/bench-update5-events.txt)

| Workload | Rust ns | K adapter ns | Change | Paired 95% interval | Control | Rust bytes / allocations | K bytes / allocations |
|---|---:|---:|---:|---:|---:|---:|---:|
| handler | 396.5 | 2,195.6 | +465.46% | +443.73 to +486.51% | -0.05% | 851.25 / 14.75 | 1,504 / 6.25 |
| checker-actions-32 | 45,785.2 | 51,832.0 | +12.40% | +11.72 to +12.79% | -0.09% | 166,300 / 1,732 | 187,073 / 1,792 |

## Routes

[Paired samples and allocation traces](oracle/bench-update5-routes.txt)

| Workload | Rust ns | K adapter ns | Change | Paired 95% interval | Control | Rust bytes / allocations | K bytes / allocations |
|---|---:|---:|---:|---:|---:|---:|---:|
| pages-classify | 52.7 | 264.1 | +400.98% | +400.35 to +403.59% | -0.06% | 0 / 0 | 256 / 1 |
| route-path | 216.6 | 58,885.5 | +28308.77% | +23445.63 to +32304.66% | -0.72% | 251.5 / 12 | 71,855.25 / 31 |
| checker-routes | 27,071.6 | 99,846.4 | +274.19% | +267.75 to +289.83% | -0.76% | 58,493 / 1,037 | 199,657 / 683 |
| checker-actions-32 | 35,758.5 | 46,303.4 | +1.58% | +0.76 to +2.97% | -0.36% | 166,300 / 1,732 | 167,352 / 1,738 |

## Collections

[Paired samples and allocation traces](oracle/bench-update5-collections.txt)

| Workload | Rust ns | K adapter ns | Change | Paired 95% interval | Control | Rust bytes / allocations | K bytes / allocations |
|---|---:|---:|---:|---:|---:|---:|---:|
| collection-count | 17.8 | 54.7 | +217.75% | +205.55 to +264.24% | -0.18% | 26.5 / 0.25 | 269 / 2.5 |
| origin-add | 4.2 | 239.1 | +5657.11% | +5625.72 to +5674.02% | +0.00% | 0 / 0 | 924 / 9 |
| checker-collections | 18,782.6 | 25,628.9 | +36.44% | +35.68 to +38.75% | -0.33% | 47,613 / 635 | 63,809 / 802 |
| checker-actions-32 | 46,541.0 | 47,869.8 | +2.64% | -0.84 to +3.11% | -0.73% | 166,300 / 1,732 | 173,492 / 1,752 |

## Data

[Paired samples and allocation traces](oracle/bench-update5-data.txt)

| Workload | Rust ns | K adapter ns | Change | Paired 95% interval | Control | Rust bytes / allocations | K bytes / allocations |
|---|---:|---:|---:|---:|---:|---:|---:|
| json | 2,946.0 | 4,442.1 | +51.17% | +49.93 to +54.39% | -0.34% | 5,962 / 87 | 5,880 / 29 |
| text | 338.2 | 610.0 | +80.08% | +67.69 to +92.97% | -1.30% | 1,507 / 11 | 3,048 / 19 |
| inline | 1,618.2 | 2,954.9 | +85.84% | +83.14 to +88.33% | -0.23% | 3,796 / 52 | 8,336 / 37 |
| checker-json | 16,677.1 | 26,750.7 | +64.86% | +62.27 to +67.54% | -0.66% | 35,986 / 557 | 67,026 / 751 |
| checker-inline | 15,270.2 | 25,450.5 | +66.84% | +64.63 to +69.65% | -0.57% | 33,820 / 522 | 69,482 / 759 |

## Checks

[Paired samples and allocation traces](oracle/bench-update5-checks.txt)

| Workload | Rust ns | K adapter ns | Change | Paired 95% interval | Control | Rust bytes / allocations | K bytes / allocations |
|---|---:|---:|---:|---:|---:|---:|---:|
| midi | 168.9 | 1,631.0 | +837.71% | +822.87 to +843.19% | +0.29% | 128 / 4 | 2,344 / 19 |
| reject | 351.6 | 2,274.3 | +560.98% | +552.87 to +672.94% | +0.36% | 653 / 8 | 3,368 / 21 |
| checker-commands | 34,766.3 | 58,973.3 | +69.91% | +68.05 to +73.97% | -0.44% | 101,540 / 1,200 | 160,664 / 1,568 |

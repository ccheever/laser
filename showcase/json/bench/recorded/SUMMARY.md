[observed] Unofficial Studio B recordings. Ratios are time relative to simdjson; larger is slower. Each file has equal geometric-mean weight. Invalid documents are excluded from full-parse ratios.

[observed] 2026-10-30-studio-b-1.jsonl: 2026-10-30T16:05:08.198Z to 2026-10-30T16:17:30.983Z; 3348 measurements; one-minute load 1.43–5.37 (median 1.92). Binary SHA-256 `9edf2bf93d571c08f0042524cf86d9084c2e38a1316ef68b16e2aefa1b74fdd8`.

| Set | Tier | Files accepted / refused | (a) Rust | (c) O3 | (c) O0 | O0 / O3 |
|---|---|---:|---:|---:|---:|---:|
| parity | 1 | 10 / 0 | 6.935× | 10.688× | 268.105× | 25.085× |
| parity | 2 | 10 / 0 | 12.358× | 14.951× | 440.589× | 29.469× |
| parity | 3 | 10 / 0 | 8.776× | 12.095× | 278.528× | 23.028× |
| heldout | 1 | 20 / 1 | 5.635× | 8.763× | 228.581× | 26.085× |
| heldout | 2 | 21 / 0 | 10.279× | 12.453× | 400.142× | 32.131× |
| heldout | 3 | 20 / 1 | 6.969× | 9.604× | 236.489× | 24.624× |

| Set / tier | Rust round-ratio range | C O3 round-ratio range | C O0 round-ratio range |
|---|---:|---:|---:|
| parity / 1 | 6.805–7.030× | 10.547–10.872× | 261.983–272.009× |
| parity / 2 | 12.134–12.518× | 14.374–15.058× | 413.533–445.144× |
| parity / 3 | 8.634–8.835× | 11.889–12.266× | 272.522–282.828× |
| heldout / 1 | 5.561–5.719× | 8.600–8.916× | 224.757–231.798× |
| heldout / 2 | 9.872–10.456× | 12.052–12.547× | 372.490–398.760× |
| heldout / 3 | 6.826–7.096× | 9.523–9.774× | 232.546–239.287× |

[observed] 2026-10-30-studio-b-2.jsonl: 2026-10-30T16:17:49.953Z to 2026-10-30T16:30:18.996Z; 3348 measurements; one-minute load 1.78–8.99 (median 2.65). Binary SHA-256 `9edf2bf93d571c08f0042524cf86d9084c2e38a1316ef68b16e2aefa1b74fdd8`.

| Set | Tier | Files accepted / refused | (a) Rust | (c) O3 | (c) O0 | O0 / O3 |
|---|---|---:|---:|---:|---:|---:|
| parity | 1 | 10 / 0 | 6.962× | 10.626× | 267.753× | 25.198× |
| parity | 2 | 10 / 0 | 12.245× | 14.901× | 442.539× | 29.698× |
| parity | 3 | 10 / 0 | 8.805× | 12.027× | 276.905× | 23.024× |
| heldout | 1 | 20 / 1 | 5.640× | 8.700× | 227.477× | 26.147× |
| heldout | 2 | 21 / 0 | 10.299× | 12.479× | 400.569× | 32.100× |
| heldout | 3 | 20 / 1 | 6.961× | 9.583× | 236.016× | 24.629× |

| Set / tier | Rust round-ratio range | C O3 round-ratio range | C O0 round-ratio range |
|---|---:|---:|---:|
| parity / 1 | 6.856–7.026× | 10.518–10.693× | 263.705–271.076× |
| parity / 2 | 11.930–12.412× | 14.597–14.944× | 432.246–445.516× |
| parity / 3 | 8.724–8.823× | 11.929–12.225× | 272.915–279.706× |
| heldout / 1 | 5.527–5.755× | 8.603–8.782× | 223.644–229.796× |
| heldout / 2 | 10.079–10.328× | 12.425–12.716× | 392.409–399.643× |
| heldout / 3 | 6.917–7.065× | 9.565–9.784× | 232.965–238.863× |

[observed] 2026-10-30-studio-b-profile-1.jsonl: 2026-10-30T16:04:49.614Z to 2026-10-30T16:05:08.127Z; 540 measurements; one-minute load 2.02–2.43 (median 2.21). Binary SHA-256 `9edf2bf93d571c08f0042524cf86d9084c2e38a1316ef68b16e2aefa1b74fdd8`.

| Arm | Mean indexing share | Mean serial share | Per-file indexing range | Stage sum / full | Round indexing-share range |
|---|---:|---:|---:|---:|---:|
| a-rust | 54.16% | 45.84% | 45.19%–64.67% | 0.998 | 53.90%–54.89% |
| b-simdjson | 40.73% | 59.27% | 24.27%–57.61% | 0.995 | 40.35%–41.09% |

[observed] 2026-10-30-studio-b-profile-2.jsonl: 2026-10-30T16:17:31.055Z to 2026-10-30T16:17:49.885Z; 540 measurements; one-minute load 5.02–10.92 (median 9.00). Binary SHA-256 `9edf2bf93d571c08f0042524cf86d9084c2e38a1316ef68b16e2aefa1b74fdd8`.

| Arm | Mean indexing share | Mean serial share | Per-file indexing range | Stage sum / full | Round indexing-share range |
|---|---:|---:|---:|---:|---:|
| a-rust | 54.54% | 45.46% | 45.38%–64.23% | 0.992 | 54.11%–55.00% |
| b-simdjson | 40.68% | 59.32% | 24.17%–57.69% | 0.994 | 40.12%–41.06% |


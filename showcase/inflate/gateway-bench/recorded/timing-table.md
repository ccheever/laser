# Unofficial gateway timings

[observed] Each entry is inflated decimal MB/s (time / zlib-ng).

| Set / cell | zlib-ng | system-zlib | fflate-hermes-app | fflate-node-app | zlib-ng-adler | fflate-hermes-whole | fflate-node-whole | libdeflate-diagnostic |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| parity / control | 194.1 (1.00×) | 153.2 (1.27×) | 1.2 (165.41×) | 4.7 (41.19×) | 178.4 (1.09×) | 3.3 (59.70×) | 4.3 (45.57×) | 484.9 (0.40×) |
| parity / dispatch | 1346.0 (1.00×) | 1262.7 (1.07×) | 9.6 (139.53×) | 17.3 (77.86×) | 1284.6 (1.05×) | 16.7 (80.81×) | 44.4 (30.33×) | — |
| parity / ready-base | 2371.7 (1.00×) | 3190.4 (0.74×) | 21.4 (110.65×) | 38.6 (61.51×) | 2248.7 (1.05×) | 39.4 (60.16×) | 342.4 (6.93×) | — |
| parity / ready1m | 3110.5 (1.00×) | 4632.8 (0.67×) | 44.9 (69.32×) | 261.0 (11.92×) | 2889.3 (1.08×) | 50.1 (62.12×) | 556.5 (5.59×) | — |
| parity / ready3m | 3003.2 (1.00×) | 4442.6 (0.68×) | 41.2 (72.92×) | 272.6 (11.01×) | 2823.8 (1.06×) | 49.9 (60.23×) | 760.5 (3.95×) | — |
| parity / dictionary-test | 9731.6 (1.00×) | 7613.0 (1.28×) | 76.0 (128.00×) | 608.6 (15.99×) | 7927.7 (1.23×) | 81.4 (119.53×) | 645.1 (15.09×) | — |
| heldout / control | 190.1 (1.00×) | 150.9 (1.26×) | 2.8 (68.22×) | 3.9 (49.09×) | 172.5 (1.10×) | 3.0 (64.16×) | 3.9 (49.33×) | 460.5 (0.41×) |
| heldout / dispatch | 1414.3 (1.00×) | 1311.6 (1.08×) | 10.4 (136.28×) | 18.8 (75.03×) | 1366.3 (1.04×) | 17.0 (83.40×) | 37.5 (37.71×) | — |
| heldout / ready-base | 1590.7 (1.00×) | 2224.9 (0.71×) | 15.9 (99.82×) | 25.2 (63.16×) | 1539.4 (1.03×) | 32.3 (49.24×) | 254.3 (6.26×) | — |
| heldout / ready1m | 3675.9 (1.00×) | 5450.7 (0.67×) | 46.6 (78.88×) | 230.1 (15.98×) | 3355.8 (1.10×) | 52.1 (70.52×) | 592.5 (6.20×) | — |
| heldout / ready3m | 3697.9 (1.00×) | 5473.6 (0.68×) | 45.1 (82.07×) | 325.7 (11.35×) | 3375.7 (1.10×) | 52.6 (70.32×) | 812.0 (4.55×) | — |
| heldout / dictionary-test | 10086.7 (1.00×) | 8091.0 (1.25×) | 74.0 (136.38×) | 572.2 (17.63×) | 8031.3 (1.26×) | 81.2 (124.25×) | 1003.5 (10.05×) | — |

[observed] Libdeflate has only independent control packets (12/102 messages), with a final empty block appended.
[observed] Per-message seven-round medians, then equal-session geometric mean; cell throughput is sum(bytes)/sum(times).
[observed] Native calls use whole messages; app fflate uses 64-byte pushes to 64 KiB output, then 1 KiB pushes; yields are excluded.

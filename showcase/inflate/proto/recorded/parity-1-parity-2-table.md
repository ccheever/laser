[observed] Unofficial shared Studio A; decimal inflated MB/s. Ratios are time / reference.

| Session / cell | zlib-ng MB/s | system MB/s | C MB/s | C / ng | C / system | no-vec MB/s | no-vec / ng | no-vec / system |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| parity-1 / control | 194 | 156 | 226 | 0.856 | 0.688 | 228 | 0.851 | 0.684 |
| parity-1 / dispatch | 1355 | 1288 | 1237 | 1.095 | 1.041 | 1240 | 1.092 | 1.038 |
| parity-1 / ready-base | 2368 | 3199 | 2744 | 0.863 | 1.166 | 2697 | 0.878 | 1.186 |
| parity-1 / ready1m | 3099 | 4625 | 3236 | 0.958 | 1.429 | 3309 | 0.937 | 1.398 |
| parity-1 / ready3m | 3005 | 4492 | 3178 | 0.946 | 1.414 | 3178 | 0.945 | 1.413 |
| parity-1 / dictionary-test | 9743 | 7664 | 9736 | 1.001 | 0.787 | 9870 | 0.987 | 0.776 |
| parity-2 / control | 195 | 155 | 231 | 0.841 | 0.668 | 229 | 0.851 | 0.676 |
| parity-2 / dispatch | 1315 | 1280 | 1291 | 1.018 | 0.991 | 1291 | 1.018 | 0.991 |
| parity-2 / ready-base | 2373 | 3216 | 2740 | 0.866 | 1.174 | 2663 | 0.891 | 1.208 |
| parity-2 / ready1m | 3103 | 4626 | 3299 | 0.941 | 1.402 | 3325 | 0.933 | 1.391 |
| parity-2 / ready3m | 3037 | 4524 | 3195 | 0.951 | 1.416 | 3193 | 0.951 | 1.417 |
| parity-2 / dictionary-test | 9729 | 7685 | 9870 | 0.986 | 0.779 | 9893 | 0.983 | 0.777 |

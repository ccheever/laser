# Before the frame driver

The comparison uses compiler 9d7587d8. It includes the sparse solver
through the real layout API. The outer frame and its out-of-flow queue
still run in Rust. Each CSV holds fifteen alternating pairs and Rust
controls. Ranks 4 and 12 bound the median change. Positive is slower.
The audit snapshot combines the clean eleven-group run on 586e32166
with the later tracks, place, lanes and support reruns on 1858cfa39.
The source manifest and all guards passed the combined digest audit.

| Workload | Median change | Ranks 4 and 12 | Rust control median | Rust RSS in bytes | K RSS in bytes |
|---|---|---|---|---|---|
| [repeat-template](oracle/repeat-template.csv) | -21.81% | -26.38 to -16.89% | -0.78% | 3,096,576 | 2,736,128 |
| [block](oracle/block.csv) | -0.05% | -4.23 to +3.86% | -0.04% | 5,029,888 | 5,046,272 |
| [alignment](geometry/oracle/alignment.csv) | +184.77% | +147.69 to +210.33% | +0.14% | 2,572,288 | 2,572,288 |
| [solve](geometry/oracle/solve.csv) | +7.73% | +6.77 to +8.24% | -1.10% | 3,833,856 | 3,817,472 |
| [placement](place/oracle/placement.csv) | +73.35% | +71.46 to +78.21% | +0.01% | 3,014,656 | 3,014,656 |
| [waterfall](lanes/oracle/waterfall.csv) | +214.78% | +193.70 to +343.89% | -2.08% | 2,506,752 | 2,523,136 |
| [columns](support/oracle/columns.csv) | +181.88% | +151.93 to +183.91% | +0.16% | 2,506,752 | 2,523,136 |
| [section-append](lane_updates/oracle/section-append.csv) | +6.72% | +1.44 to +12.04% | -1.70% | 5,488,640 | 5,537,792 |
| [section-resize](lane_updates/oracle/section-resize.csv) | +17.73% | +13.63 to +20.40% | -1.47% | 5,783,552 | 5,914,624 |
| [section-sparse](patch/oracle/section-sparse.csv) | +22.82% | +20.72 to +23.69% | +0.04% | 5,111,808 | 5,455,872 |
| [section-dense](patch/oracle/section-dense.csv) | +14.12% | -2.04 to +26.31% | -1.33% | 5,275,648 | 5,537,792 |
| [section-position](position/oracle/section-position.csv) | +14.56% | +12.93 to +15.83% | +0.64% | 3,751,936 | 3,784,704 |
| [section-fixed](simple/oracle/section-fixed.csv) | +33.72% | +26.84 to +59.55% | -2.14% | 4,931,584 | 4,997,120 |
| [section-flex](simple/oracle/section-flex.csv) | +32.92% | +30.44 to +40.65% | +1.43% | 5,177,344 | 5,029,888 |
| [joined-solve](oracle/joined-solve.csv) | +39.70% | +37.47 to +41.17% | +0.67% | 3,883,008 | 4,014,080 |
| [lane-resume](oracle/lane-resume.csv) | +140.92% | +122.98 to +149.91% | -1.47% | 4,161,536 | 4,341,760 |
| [lane-cold](oracle/lane-cold.csv) | +21.57% | +20.50 to +23.40% | +0.20% | 4,063,232 | 4,128,768 |
| [joined-append](lane_updates/oracle/joined-append.csv) | +29.33% | +23.33 to +52.55% | +0.66% | 5,636,096 | 5,849,088 |
| [joined-resize](lane_updates/oracle/joined-resize.csv) | +32.85% | +27.16 to +63.22% | -1.15% | 6,078,464 | 6,111,232 |
| [joined-sparse](patch/oracle/joined-sparse.csv) | +38.91% | +34.40 to +40.57% | -0.90% | 5,210,112 | 5,619,712 |
| [joined-dense](patch/oracle/joined-dense.csv) | +34.33% | +30.49 to +55.31% | -1.07% | 5,521,408 | 5,668,864 |
| [joined-position](position/oracle/joined-position.csv) | +66.17% | +62.47 to +72.63% | -2.93% | 3,850,240 | 3,932,160 |
| [joined-fixed](simple/oracle/joined-fixed.csv) | +87.11% | +57.74 to +89.16% | -2.86% | 5,308,416 | 5,275,648 |
| [joined-flex](simple/oracle/joined-flex.csv) | +100.76% | +91.29 to +131.50% | -0.04% | 5,160,960 | 5,423,104 |

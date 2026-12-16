# Layout, text measurement and transform inputs

Run `./check.sh` here after sourcing the lane environment.
The [observer](../corpus_cases/README.md) runs each original body in
its own process. Eight failures match the stock integration suite.
Four independent probes reach the remaining scroller, popover,
modal and transform inputs after those assertions.

| Original file | Cases | Source calls | Stock failures |
|---|---:|---:|---:|
| it/fixed_beside.rs | 4 | 19 | 0 |
| it/flex_on_block.rs | 4 | 101 | 0 |
| it/glass_tint.rs | 7 | 75 | 0 |
| it/grouped_page.rs | 6 | 16 | 0 |
| it/grouped_section_layout.rs | 1 | 11 | 0 |
| it/height_binding.rs | 3 | 10 | 0 |
| it/insets.rs | 5 | 9 | 1 |
| it/multicol_width.rs | 1 | 1 | 0 |
| it/negative_margin.rs | 2 | 6 | 0 |
| it/rem.rs | 5 | 16 | 3 |
| it/scroll_grows.rs | 8 | 54 | 1 |
| it/text_px_width.rs | 29 | 269 | 0 |
| it/top_layer_inheritance.rs | 2 | 2 | 2 |
| it/transform_binding.rs | 37 | 230 | 1 |
| Total | 114 | 819 | 8 |

The probes contribute 50 more calls. Both K targets scan 869 sources.
The plan checks include pre-bake and post-bake bytes where available.
K validates the returned plan frames and drives the shared compilation
and diagnostic records with observed errors and warnings. Rust still
runs layout, the baker, the compiler and the original assertions.
The checker also requires both a damaged lexer and a changed plan
expectation to fail. The observation table pins the input and reply
digests for each test.

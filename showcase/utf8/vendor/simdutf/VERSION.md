# simdutf v9.3.2

[observed] The orchestrator supplied the v9.3.2 single-header release assets
and tag licenses; SHA-256 was checked locally with `shasum -a 256` on
2026-10-24. These four upstream files are unmodified. No network was used
by this lane. Sources supplied by the orchestrator:

| File | URL | SHA-256 |
|---|---|---|
| simdutf.cpp | https://github.com/simdutf/simdutf/releases/download/v9.3.2/simdutf.cpp | `526fa9bdba3c44f5811b3c6bd35ed08c6ab0fdb2e3794fb488e76e2add43877a` |
| simdutf.h | https://github.com/simdutf/simdutf/releases/download/v9.3.2/simdutf.h | `f2a3a6db68c0d85316bcde2fae6239a92949eecbdf7e15f6e50c82e7baf81ed7` |
| LICENSE-MIT | https://github.com/simdutf/simdutf/blob/v9.3.2/LICENSE-MIT | `fc8dbc04e03ad4efc08a647ffe7f995b811a95bc04c0e85a56d5277c6593fa5f` |
| LICENSE-APACHE | https://github.com/simdutf/simdutf/blob/v9.3.2/LICENSE-APACHE | `3d34610fc6b5e1b0bfe4e2f36171c2d62c28ef05cb8d704f5a0073be41a43b3d` |

[observed] The supplied license texts offer MIT or Apache-2.0 licensing.
The bridge is separate in `../../harness/simdutf_bridge.cpp`.
`../../harness/build.rs` invokes `clang++ -O3 -mcpu=native -std=c++17 -DNDEBUG -fPIC -c`
for each translation unit, includes this directory, archives with `ar crs`,
and links `libc++` (`cargo:rustc-link-lib=c++`). The translation units target the host CPU;
simdutf still selects its implementation at runtime. `arm-b --check FILE` and
`arm-b-errors --check FILE` print the selected implementation once to stderr
while stdout remains `valid` or `invalid`.

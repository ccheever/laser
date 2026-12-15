# External Rust work in Exact3

At Rust `fa6a2bcc0b30` and Laser `471fed024fbc`, the 316 Cargo.toml files contain 313 packages and three virtual manifests. Excluding the standalone js/test262 runner gives **138 direct normal packages**. Including the runner adds only oxc_diagnostics. Nine further packages occur only through build or dev dependencies. The tables exclude the runner and keep those nine visible.

Count distinct consuming package directories. Resolve workspace inheritance and renamed packages, include target-specific and optional declarations, and omit path dependencies. This is manifest demand, not a guarantee that a feature runs on each target. **Unported** means no coverage ledger or every row untouched. Of 73 port directories, 68 record some work. The five untouched ledgers are cli/op, contract/certify-validator, motion, painted, session/host. Some already contain draft K.

Sort by unported normal users, then by unported users across all dependency kinds. The extra column counts only additional build or test consumers. Outside counts normal users without any port directory. Partial ports can still need the work. The first table includes every dependency declared by any of the 73, including test tools. Port links lead to interface plans. Check the adjacent research and coverage before assuming support.

## Dependencies encountered or declared in ports

| Package | Unported | Extra | Outside | Port directories, all kinds | K scope | Missing or unverified |
| --- | ---: | ---: | ---: | --- | --- | --- |
| serde_json | 70 | 21 | 68 | [cli/governs](../cli/governs/README.md), [cli/op](../cli/op/README.md), [delivery](../delivery/README.md), [diag](../diag/README.md), [engine/api](../engine/api/README.md), [engine/core-eval](../engine/core-eval/README.md), [engine/wire](../engine/wire/README.md), [filesystem](../filesystem/README.md), [fs](../fs/README.md), [grants](../grants/README.md), [js/value](../js/value/README.md), [kernel/schema](../kernel/schema/README.md), [layout/api](../layout/api/README.md), [modules/documents-parity](../modules/documents-parity/README.md), [painted](../painted/README.md), [plan](../plan/README.md), [route](../route/README.md), [scene](../scene/README.md), [secrets](../secrets/README.md), [session/host](../session/host/README.md), [store/operation](../store/operation/README.md), [svg-parse](../svg-parse/README.md), [vector](../vector/README.md) | Whole-slice acceptance, compact Value order, quoting and one string token in [base/json.lsrk](../base/json.lsrk). Also see js/value/parse.lsrk and route/codec.lsrk for format-specific readers. | Streaming arbitrary values, options, typed deserialization, diagnostics and all-input equivalence. |
| serde | 50 | 6 | 47 | [cli/governs](../cli/governs/README.md), [cli/op](../cli/op/README.md), [contract/certify-validator](../contract/certify-validator/README.md), [delivery](../delivery/README.md), [diag](../diag/README.md), [engine/api](../engine/api/README.md), [engine/slice](../engine/slice/README.md), [engine/style/api](../engine/style/api/README.md), [kernel/schema](../kernel/schema/README.md), [location](../location/README.md), [model](../model/README.md), [modules/builtins-parity](../modules/builtins-parity/README.md), [modules/documents-parity](../modules/documents-parity/README.md), [plan](../plan/README.md), [route](../route/README.md), [scene](../scene/README.md), [secrets](../secrets/README.md), [session/host](../session/host/README.md), [session/verify/api](../session/verify/api/README.md), [toolchain/api](../toolchain/api/README.md), [vector](../vector/README.md) | Explicit field and variant decoding in [model/serde.lsrk](../model/serde.lsrk). Per-schema readers in kernel/schema/build/json.lsrk and route/codec.lsrk. | Remaining schemas, generic visitors, attributes, renames, defaults and matching errors. |
| sha2 | 31 | 7 | 30 | [data/crypto](../data/crypto/README.md), [delivery](../delivery/README.md), [diag](../diag/README.md), [filesystem](../filesystem/README.md), [fs](../fs/README.md), [kernel/schema](../kernel/schema/README.md), [modules/documents-parity](../modules/documents-parity/README.md), [plan](../plan/README.md), [secrets](../secrets/README.md), [session/host](../session/host/README.md), [store/collection-api](../store/collection-api/README.md), [store/operation](../store/operation/README.md), [trust](../trust/README.md) | SHA-256 and SHA-512 in [base/digest.lsrk](../base/digest.lsrk). Incremental SHA-256 state in store/operation/sha256.lsrk. | Reusable streaming and reset API, other variants and integration at the remaining hash sites. |
| libc | 15 | 6 | 15 | [filesystem](../filesystem/README.md), [fs](../fs/README.md), [secrets](../secrets/README.md), [store/sqlite](../store/sqlite/README.md) | No general libc replacement. fs/windows_path.lsrk and filesystem/bytes.lsrk cover local data processing. | Native system calls, ABI adapters, errno and resource lifetimes. |
| rustix | 14 | 1 | 14 | [delivery](../delivery/README.md), [secrets](../secrets/README.md), [store/sqlite](../store/sqlite/README.md) | No syscall replacement found. K handles specific values such as secret names in secrets/lib.lsrk. | Platform file descriptor, permission and filesystem operations, including failure and cleanup. |
| getrandom | 11 | 0 | 11 | [fs](../fs/README.md) | No OS entropy provider identified in fs. | Platform entropy acquisition and failure propagation. |
| tempfile | 10 | 24 | 10 | [delivery](../delivery/README.md), [engine/api](../engine/api/README.md), [engine/core](../engine/core/README.md), [fs](../fs/README.md), [painted](../painted/README.md), [secrets](../secrets/README.md), [store/conformance](../store/conformance/README.md), [store/sqlite](../store/sqlite/README.md) | Test harness dependency, including engine/core. No shared K temp directory API identified. | Test isolation, unique creation and cleanup where tests migrate. |
| toml | 9 | 11 | 9 | [cli/governs](../cli/governs/README.md), [diag](../diag/README.md), [engine/api](../engine/api/README.md), [engine/slice](../engine/slice/README.md), [engine/wire](../engine/wire/README.md), [piece-table](../piece-table/README.md) | The pieces.toml subset in [piece-table/parse.lsrk](../piece-table/parse.lsrk) and diag/pool.lsrk scalar and escape helpers. | General TOML grammar and typed decoding beyond those tables, including other configuration formats. |
| url | 8 | 1 | 8 | [grants](../grants/README.md) | Grant origin and IP spelling in [grants/origin.lsrk](../grants/origin.lsrk). Component handling in location/url.lsrk. | General URL parsing and joining, host normalization, international domains and all scheme rules. |
| base64 | 5 | 0 | 5 | [filesystem](../filesystem/README.md) | Standard padded codec in [base/codec.lsrk](../base/codec.lsrk) and filesystem/codec.lsrk. Canvas has a more permissive decoder in canvas/seam.lsrk. | Other alphabets, padding policies and streaming. Preserve the canvas dialect. |
| libm | 5 | 0 | 4 | [color](../color/README.md), [engine/core-eval](../engine/core-eval/README.md), [engine/stdlib](../engine/stdlib/README.md), [game/math](../game/math/README.md), [layout/api](../layout/api/README.md), [layout/unit](../layout/unit/README.md), [motion](../motion/README.md), [sdui/wire](../sdui/wire/README.md) | Binary32 routines in game/math/scalar.lsrk, turn.lsrk and power.lsrk. exp, log, pow and remainder in [sdui/wire/libm.lsrk](../sdui/wire/libm.lsrk). Layout rounding in layout/unit/lib.lsrk. | Other functions, platform rounding and exceptional inputs outside each tested domain. |
| oxc_allocator | 4 | 0 | 4 | [delivery](../delivery/README.md) | Native arena growth examples in base/vector.lsrk. | AST arena lifetime, node ownership and release for delivery. |
| oxc_parser | 4 | 0 | 4 | [delivery](../delivery/README.md) | No general JavaScript parser identified in delivery. js/admit/text.lsrk covers lexical operations. | Parsing, syntax diagnostics and the delivery AST queries. |
| oxc_span | 4 | 0 | 4 | [delivery](../delivery/README.md) | Local offsets in js/admit/text.lsrk. | Source span and location mapping for the parser in delivery. |
| png | 2 | 3 | 2 | [painted](../painted/README.md) | No PNG codec found in painted. modules/builtins-parity handles a share validation case only. | Image encoding, decoding and raster oracle fidelity. |
| windows-sys | 2 | 0 | 2 | [filesystem](../filesystem/README.md), [fs](../fs/README.md), [secrets](../secrets/README.md) | Windows path logic in [fs/windows_path.lsrk](../fs/windows_path.lsrk). | Win32 handles, I/O, platform errors and cleanup. |
| pollster | 1 | 21 | 1 | [gpu/painter](../gpu/painter/README.md) | No K executor identified in gpu/painter. | Host future execution and wakeup behavior where still required. |
| ring | 1 | 5 | 1 | [delivery](../delivery/README.md), [modules/subtle-crypto](../modules/subtle-crypto/README.md), [trust](../trust/README.md) | Experimental Ed25519 verification in [trust/ed25519.lsrk](../trust/ed25519.lsrk) with field.lsrk and data/crypto SHA-512. modules/subtle-crypto/lib.lsrk checks framing only. | Other signature algorithms, signing, authenticated encryption, randomness and production assurance. |
| rusqlite | 1 | 1 | 1 | [store/sqlite](../store/sqlite/README.md) | Record and cell sizing in [store/sqlite/native.lsrk](../store/sqlite/native.lsrk). | Actual SQLite connections, SQL, transactions, errors, persistence and resource release. |
| tiny-skia | 0 | 2 | 0 | [gpu/painter](../gpu/painter/README.md), [painted](../painted/README.md) | Path and destination rules in [gpu/painter/path.lsrk](../gpu/painter/path.lsrk) and gpu/painter/destination.lsrk. | Pixel rasterization, blending and image comparisons. |
| arcstr | 0 | 0 | 0 | [plan](../plan/README.md) | Plan readers borrow slices in plan/reader.lsrk. | Durable shared strings and substring ownership. |
| form_urlencoded | 0 | 0 | 0 | [plan](../plan/README.md) | Plus handling and percent-decoding logic in [location/url.lsrk](../location/url.lsrk). | Plan-specific query integration and a general form pair iterator and serializer. |
| hashbrown | 0 | 0 | 0 | [layout/api](../layout/api/README.md) | Bounded integer and immutable byte-key maps in [base/table.lsrk](../base/table.lsrk). | Layout-specific keys, growth, iteration and allocation policy. |
| p256 | 0 | 0 | 0 | [modules/subtle-crypto](../modules/subtle-crypto/README.md) | No verified curve arithmetic identified in modules/subtle-crypto. Its lib.lsrk checks key, IV and message lengths. | Curve operations, key formats and the required signing and verification paths. |
| same-file | 0 | 0 | 0 | [delivery](../delivery/README.md) | No file identity implementation identified in delivery. | Stable identity and link semantics across platforms. |
| simdutf8 | 0 | 0 | 0 | [plan](../plan/README.md) | Portable validity checks in [plan/reader.lsrk](../plan/reader.lsrk) and base/text.lsrk. | SIMD acceleration, throughput and remaining call-site integration. |
| thiserror | 0 | 0 | 0 | [delivery](../delivery/README.md) | Concrete refusal paths in [delivery/faults.lsrk](../delivery/faults.lsrk). | Mapping remaining error variants, causes, conversions and exact text. |
| triomphe | 0 | 0 | 0 | [plan](../plan/README.md) | No equivalent shared owner identified in plan. | Shared ownership and final release of plan storage. |

## Evidence in the lane notes

These links locate implementation and scope notes. General terms such as ring buffers, quoted strings, HTTP links and Cargo.toml filenames do not establish use of the corresponding packages. Mentions of ibex-bc in offline build failures are resolution issues outside those port bodies. The fnv, crc32fast and crc32c crates used for base comparison are oracle tools here.

* serde_json — [engine/wire research.md:12](../engine/wire/research.md#L12), [grants research.md:70](../grants/research.md#L70), [js/value research.md:29](../js/value/research.md#L29), [model research.md:59](../model/research.md#L59), [route research.md:10](../route/research.md#L10), [store/operation research.md:21](../store/operation/research.md#L21), [svg-parse research.md:16](../svg-parse/research.md#L16)
* serde — [model research.md:11](../model/research.md#L11), [location README.md:20](../location/README.md#L20), [kernel/schema research.md:21](../kernel/schema/research.md#L21), [session/verify/api README.md:5](../session/verify/api/README.md#L5)
* sha2 — [store/operation research.md:21](../store/operation/research.md#L21)
* libm — [engine/stdlib research.md:7](../engine/stdlib/research.md#L7), [game/math research.md:19](../game/math/research.md#L19), [layout/unit research.md:11](../layout/unit/research.md#L11), [sdui/wire research.md:49](../sdui/wire/research.md#L49)
* url — [grants research.md:35](../grants/research.md#L35), [location research.md:16](../location/research.md#L16)
* toml — [piece-table research.md:3](../piece-table/research.md#L3)
* base64 — [canvas research.md:31](../canvas/research.md#L31), [filesystem research.md:16](../filesystem/research.md#L16)
* simdutf8 — [plan research.md:46](../plan/research.md#L46)
* ring — [trust research.md:7](../trust/research.md#L7)
* tempfile — [engine/core README.md:43](../engine/core/README.md#L43)

## Full priority order

All 147 packages including the 28 above. An empty port count means no direct consumer in the survey and no package replacement credited here. Counts overlap across packages.

| Dependency | Unported | Extra | Outside | Ports |
| --- | ---: | ---: | ---: | ---: |
| serde_json | 70 | 21 | 68 | 23 |
| serde | 50 | 6 | 47 | 21 |
| sha2 | 31 | 7 | 30 | 13 |
| libc | 15 | 6 | 15 | 4 |
| rustix | 14 | 1 | 14 | 3 |
| getrandom | 11 | 0 | 11 | 1 |
| tempfile | 10 | 24 | 10 | 8 |
| toml | 9 | 11 | 9 | 6 |
| url | 8 | 1 | 8 | 1 |
| base64 | 5 | 0 | 5 | 1 |
| icu_casemap | 5 | 0 | 5 | — |
| libm | 5 | 0 | 4 | 8 |
| cssparser | 4 | 1 | 4 | — |
| jni | 4 | 1 | 4 | — |
| icu_normalizer | 4 | 0 | 4 | — |
| oxc_allocator | 4 | 0 | 4 | 1 |
| oxc_ast | 4 | 0 | 4 | — |
| oxc_parser | 4 | 0 | 4 | 1 |
| oxc_span | 4 | 0 | 4 | 1 |
| icu_locale_core | 3 | 0 | 3 | — |
| icu_provider | 3 | 0 | 3 | — |
| ureq | 2 | 5 | 2 | — |
| png | 2 | 3 | 2 | 1 |
| syn | 2 | 2 | 2 | — |
| ibex-compile | 2 | 1 | 2 | — |
| regex | 2 | 1 | 2 | — |
| dispatch2 | 2 | 0 | 2 | — |
| futures-util | 2 | 0 | 2 | — |
| ibex-heap | 2 | 0 | 2 | — |
| ibex-value | 2 | 0 | 2 | — |
| ibex-vm | 2 | 0 | 2 | — |
| icu_calendar | 2 | 0 | 2 | — |
| icu_collator | 2 | 0 | 2 | — |
| icu_datetime | 2 | 0 | 2 | — |
| icu_decimal | 2 | 0 | 2 | — |
| icu_experimental | 2 | 0 | 2 | — |
| icu_list | 2 | 0 | 2 | — |
| icu_locale_fallback | 2 | 0 | 2 | — |
| icu_plurals | 2 | 0 | 2 | — |
| icu_time | 2 | 0 | 2 | — |
| nix | 2 | 0 | 2 | — |
| objc2 | 2 | 0 | 2 | — |
| objc2-quartz-core | 2 | 0 | 2 | — |
| oxc_ast_visit | 2 | 0 | 2 | — |
| postcard | 2 | 0 | 2 | — |
| quote | 2 | 0 | 2 | — |
| raw-window-handle | 2 | 0 | 2 | — |
| signal-hook | 2 | 0 | 2 | — |
| smol_str | 2 | 0 | 2 | — |
| wasmparser | 2 | 0 | 2 | — |
| wgpu | 2 | 0 | 2 | — |
| windows-sys | 2 | 0 | 2 | 3 |
| writeable | 2 | 0 | 2 | — |
| pollster | 1 | 21 | 1 | 1 |
| naga | 1 | 8 | 1 | — |
| ring | 1 | 5 | 1 | 3 |
| objc2-metal | 1 | 2 | 1 | — |
| flate2 | 1 | 1 | 1 | — |
| objc2-foundation | 1 | 1 | 1 | — |
| proc-macro2 | 1 | 1 | 1 | — |
| rusqlite | 1 | 1 | 1 | 1 |
| winit | 1 | 1 | 1 | — |
| arc-swap | 1 | 0 | 1 | — |
| ash | 1 | 0 | 1 | — |
| block2 | 1 | 0 | 1 | — |
| brotlic | 1 | 0 | 1 | — |
| chrono | 1 | 0 | 1 | — |
| chrono-tz | 1 | 0 | 1 | — |
| core-foundation | 1 | 0 | 1 | — |
| core-foundation-sys | 1 | 0 | 1 | — |
| cpal | 1 | 0 | 1 | — |
| fixed_decimal | 1 | 0 | 1 | — |
| futures-channel | 1 | 0 | 1 | — |
| glob | 1 | 0 | 1 | — |
| gpu-allocator | 1 | 0 | 1 | — |
| gtk4 | 1 | 0 | 1 | — |
| http | 1 | 0 | 1 | — |
| http-body-util | 1 | 0 | 1 | — |
| httparse | 1 | 0 | 1 | — |
| hyper | 1 | 0 | 1 | — |
| hyper-util | 1 | 0 | 1 | — |
| ibex-bc | 1 | 0 | 1 | — |
| ibex-seam | 1 | 0 | 1 | — |
| ibex-standalone | 1 | 0 | 1 | — |
| icu_calendar_data | 1 | 0 | 1 | — |
| icu_casemap_data | 1 | 0 | 1 | — |
| icu_collator_data | 1 | 0 | 1 | — |
| icu_collections | 1 | 0 | 1 | — |
| icu_datetime_data | 1 | 0 | 1 | — |
| icu_decimal_data | 1 | 0 | 1 | — |
| icu_experimental_data | 1 | 0 | 1 | — |
| icu_list_data | 1 | 0 | 1 | — |
| icu_locale | 1 | 0 | 1 | — |
| icu_locale_fallback_data | 1 | 0 | 1 | — |
| icu_normalizer_data | 1 | 0 | 1 | — |
| icu_pattern | 1 | 0 | 1 | — |
| icu_plurals_data | 1 | 0 | 1 | — |
| icu_time_data | 1 | 0 | 1 | — |
| js-sys | 1 | 0 | 1 | — |
| miow | 1 | 0 | 1 | — |
| naga-types | 1 | 0 | 1 | — |
| ndk | 1 | 0 | 1 | — |
| ndk-sys | 1 | 0 | 1 | — |
| objc2-core-foundation | 1 | 0 | 1 | — |
| objc2-core-graphics | 1 | 0 | 1 | — |
| objc2-metal-performance-shaders | 1 | 0 | 1 | — |
| oxc_semantic | 1 | 0 | 1 | — |
| raw-window-metal | 1 | 0 | 1 | — |
| rustls | 1 | 0 | 1 | — |
| semver | 1 | 0 | 1 | — |
| sha1 | 1 | 0 | 1 | — |
| shlex | 1 | 0 | 1 | — |
| spirv | 1 | 0 | 1 | — |
| subtle | 1 | 0 | 1 | — |
| tar | 1 | 0 | 1 | — |
| tokio | 1 | 0 | 1 | — |
| tokio-tungstenite | 1 | 0 | 1 | — |
| toml_edit | 1 | 0 | 1 | — |
| unicode-segmentation | 1 | 0 | 1 | — |
| unicode-width | 1 | 0 | 1 | — |
| vt100 | 1 | 0 | 1 | — |
| vte | 1 | 0 | 1 | — |
| wasm-bindgen | 1 | 0 | 1 | — |
| wasm-bindgen-futures | 1 | 0 | 1 | — |
| wasmi | 1 | 0 | 1 | — |
| wayland-client | 1 | 0 | 1 | — |
| wayland-protocols | 1 | 0 | 1 | — |
| web-sys | 1 | 0 | 1 | — |
| zerotrie | 1 | 0 | 1 | — |
| zerovec | 1 | 0 | 1 | — |
| cc | 0 | 2 | 0 | — |
| tiny-skia | 0 | 2 | 0 | 2 |
| wat | 0 | 2 | 0 | — |
| brotli | 0 | 1 | 0 | — |
| ibex-ts | 0 | 1 | 0 | — |
| objc2-app-kit | 0 | 1 | 0 | — |
| scraper | 0 | 1 | 0 | — |
| ttf-parser | 0 | 1 | 0 | — |
| x11rb | 0 | 1 | 0 | — |
| arcstr | 0 | 0 | 0 | 1 |
| form_urlencoded | 0 | 0 | 0 | 1 |
| hashbrown | 0 | 0 | 0 | 1 |
| p256 | 0 | 0 | 0 | 1 |
| same-file | 0 | 0 | 0 | 1 |
| simdutf8 | 0 | 0 | 0 | 1 |
| thiserror | 0 | 0 | 0 | 1 |
| triomphe | 0 | 0 | 0 | 1 |

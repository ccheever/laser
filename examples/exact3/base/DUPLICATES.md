# Repeated helpers in the Exact3 ports

Survey at Laser `471fed024fbc`. The unit is one directory with coverage.csv. Assign nested files to their nearest crate. Count a crate once per family even if it contains several implementations. Include specialized loops inside larger routines and partial implementations such as token scanners. A family count measures opportunity, not drop-in compatibility. The links identify the implementing functions, including entry points of multi-function algorithms.

Reviewed production K by function name, body, constants and callers. Excluded base itself, fixtures, tests, replays, oracles, generated test vectors, vendor directories and wrappers already delegating the operation. Count the original of a vendored helper once. For example, game/data owns the SipHash implementation. Mixed families can overlap. A JSON escape reader can also decode hex. See [adoption notes](ADOPT.md) for the policy differences.

| Crates | Family | Functions |
| ---: | --- | ---: |
| 28 | [Hex digits, escapes and byte strings](#family-1) | 63 |
| 27 | [Byte order and substring search](#family-2) | 38 |
| 26 | [UTF-8 validation and scalar decoding](#family-3) | 36 |
| 25 | [Decimal integer output](#family-4) | 28 |
| 24 | [Byte or integer key indexes](#family-5) | 38 |
| 19 | [Whitespace scanning](#family-6) | 30 |
| 18 | [Other byte cursors and integer codecs](#family-7) | 28 |
| 17 | [Decimal integer input](#family-8) | 27 |
| 16 | [JSON tokens and readers](#family-9) | 45 |
| 15 | [UTF-8 scalar emission](#family-10) | 15 |
| 14 | [ASCII classification and case](#family-11) | 20 |
| 12 | [JSON quotes and writers](#family-12) | 25 |
| 11 | [Binary search and ordered insertion](#family-13) | 16 |
| 11 | [Sorting](#family-14) | 12 |
| 9 | [Sticky readers and writers](#family-15) | 25 |
| 7 | [SHA-256](#family-16) | 24 |
| 6 | [FNV-1a and word variants](#family-17) | 12 |
| 5 | [Float input and decimal conversion](#family-18) | 7 |
| 4 | [Bit sets](#family-19) | 5 |
| 4 | [Float output](#family-20) | 7 |
| 3 | [SplitMix](#family-21) | 3 |
| 2 | [Base64](#family-22) | 5 |
| 2 | [CRC-32 variants](#family-23) | 6 |
| 1 | [Folded visit hash](#family-24) | 1 |
| 1 | [FxHash](#family-25) | 2 |
| 1 | [LZ hash](#family-26) | 1 |
| 1 | [Modified MD5 for DXBC](#family-27) | 1 |
| 1 | [Multiply then xor](#family-28) | 1 |
| 1 | [Percent encoding and decoding](#family-29) | 5 |
| 1 | [SHA-512](#family-30) | 1 |
| 1 | [SipHash](#family-31) | 7 |
| 1 | [Spatial key hash](#family-32) | 1 |

<a id="family-1"></a>
## Hex digits, escapes and byte strings (28)

| Crate | File, line and function |
| --- | --- |
| canvas | [seam.lsrk:118 `canvas_hex4`](../canvas/seam.lsrk#L118) |
| color | [syntax.lsrk:7 `color_keyword`](../color/syntax.lsrk#L7) |
| contract/certify-validator | [json.lsrk:124 `cv_hex4`](../contract/certify-validator/json.lsrk#L124), [writer.lsrk:13 `cv_hex`](../contract/certify-validator/writer.lsrk#L13) |
| contract/syntax | [lex/literals.lsrk:3 `cs_escape`](../contract/syntax/lex/literals.lsrk#L3), [lex/text.lsrk:31 `cs_hex`](../contract/syntax/lex/text.lsrk#L31) |
| data/crypto | [uuid.lsrk:2 `crypto_format_uuid`](../data/crypto/uuid.lsrk#L2) |
| delivery | [evolution.lsrk:127 `del_mask`](../delivery/evolution.lsrk#L127) |
| diag | [json.lsrk:156 `dg_quote`](../diag/json.lsrk#L156), [pool.lsrk:102 `dg_digit`](../diag/pool.lsrk#L102), [pool.lsrk:109 `dg_hex`](../diag/pool.lsrk#L109), [pool.lsrk:138 `dg_escape`](../diag/pool.lsrk#L138), [revision.lsrk:2 `dg_revision`](../diag/revision.lsrk#L2) |
| engine/core-eval | [native_props.lsrk:7 `ce_hex4`](../engine/core-eval/native_props.lsrk#L7), [record.lsrk:1 `ce_hex`](../engine/core-eval/record.lsrk#L1) |
| engine/style/api | [json.lsrk:24 `style_hex4`](../engine/style/api/json.lsrk#L24) |
| filesystem | [bytes.lsrk:100 `fs_digit`](../filesystem/bytes.lsrk#L100), [bytes.lsrk:106 `fs_hex`](../filesystem/bytes.lsrk#L106), [codec.lsrk:113 `fs_sha`](../filesystem/codec.lsrk#L113) |
| game/data | [text.lsrk:2 `gd_hex16`](../game/data/text.lsrk#L2) |
| grants | [sha256.lsrk:182 `gr_hex_digest`](../grants/sha256.lsrk#L182), [text.lsrk:17 `gr_hex`](../grants/text.lsrk#L17) |
| js/admit | [text.lsrk:94 `ja_digit`](../js/admit/text.lsrk#L94), [text.lsrk:103 `ja_hex`](../js/admit/text.lsrk#L103), [text.lsrk:118 `ja_unicode`](../js/admit/text.lsrk#L118) |
| js/value | [json.lsrk:1 `jv_quote`](../js/value/json.lsrk#L1), [parse.lsrk:95 `jv_hex`](../js/value/parse.lsrk#L95), [parse.lsrk:126 `jv_escape`](../js/value/parse.lsrk#L126) |
| kernel/schema | [common.lsrk:22 `sc_hex`](../kernel/schema/common.lsrk#L22), [fonts.lsrk:30 `sc_escape`](../kernel/schema/fonts.lsrk#L30) |
| location | [store.lsrk:118 `loc_hex`](../location/store.lsrk#L118), [url.lsrk:12 `loc_nibble`](../location/url.lsrk#L12) |
| markdown | [json.lsrk:16 `md_unhex`](../markdown/json.lsrk#L16), [wire.lsrk:23 `md_hex`](../markdown/wire.lsrk#L23) |
| model | [serde.lsrk:25 `model_unit16`](../model/serde.lsrk#L25), [text.lsrk:122 `model_digit`](../model/text.lsrk#L122), [text.lsrk:129 `model_unhex`](../model/text.lsrk#L129), [text.lsrk:149 `model_hex_digit`](../model/text.lsrk#L149), [text.lsrk:154 `model_hex`](../model/text.lsrk#L154) |
| piece-table | [pool.lsrk:102 `pt_digit`](../piece-table/pool.lsrk#L102), [pool.lsrk:109 `pt_hex`](../piece-table/pool.lsrk#L109), [pool.lsrk:138 `pt_escape`](../piece-table/pool.lsrk#L138) |
| route | [codec.lsrk:1 `rtHex`](../route/codec.lsrk#L1), [codec.lsrk:8 `rtDigit`](../route/codec.lsrk#L8), [codec.lsrk:56 `rtQuad`](../route/codec.lsrk#L56) |
| scene | [reorder_payload.lsrk:16 `scene_hex4`](../scene/reorder_payload.lsrk#L16) |
| session/verify/api | [json.lsrk:124 `sv_hex4`](../session/verify/api/json.lsrk#L124), [walk.lsrk:131 `sv_hex64`](../session/verify/api/walk.lsrk#L131), [writer.lsrk:13 `sv_hex`](../session/verify/api/writer.lsrk#L13) |
| store/operation | [receipt.lsrk:1 `op_digit`](../store/operation/receipt.lsrk#L1), [receipt.lsrk:5 `op_nibble`](../store/operation/receipt.lsrk#L5), [receipt.lsrk:11 `op_to_hex`](../store/operation/receipt.lsrk#L11), [receipt.lsrk:20 `op_from_hex`](../store/operation/receipt.lsrk#L20) |
| store/reader | [selector.lsrk:35 `sr_hex`](../store/reader/selector.lsrk#L35) |
| svg-parse | [color.lsrk:9 `svg_parse_hex`](../svg-parse/color.lsrk#L9) |
| text/tables | [ucd.lsrk:82 `tt_hex`](../text/tables/ucd.lsrk#L82) |
| toolchain/api | [cohort.lsrk:31 `tc_digest`](../toolchain/api/cohort.lsrk#L31), [json.lsrk:124 `tc_hex4`](../toolchain/api/json.lsrk#L124), [writer.lsrk:13 `tc_hex`](../toolchain/api/writer.lsrk#L13) |
| trust | [lib.lsrk:12 `trust_nibble`](../trust/lib.lsrk#L12), [lib.lsrk:26 `trust_decode`](../trust/lib.lsrk#L26), [lib.lsrk:35 `trust_encode`](../trust/lib.lsrk#L35), [origin.lsrk:11 `trust_hexdigit`](../trust/origin.lsrk#L11) |

<a id="family-2"></a>
## Byte order and substring search (27)

| Crate | File, line and function |
| --- | --- |
| contract/certify-validator | [json.lsrk:57 `cv_cmp`](../contract/certify-validator/json.lsrk#L57) |
| delivery | [faults.lsrk:2 `del_contains_folded`](../delivery/faults.lsrk#L2) |
| diag | [pool.lsrk:26 `dg_cmp`](../diag/pool.lsrk#L26) |
| engine/core-eval | [strings.lsrk:150 `ce_index_of`](../engine/core-eval/strings.lsrk#L150), [value.lsrk:56 `ce_text_cmp`](../engine/core-eval/value.lsrk#L56) |
| filesystem | [bytes.lsrk:73 `fs_cmp`](../filesystem/bytes.lsrk#L73) |
| game/data | [text.lsrk:92 `gd_find`](../game/data/text.lsrk#L92) |
| game/durable | [bytes.lsrk:28 `gd_compare`](../game/durable/bytes.lsrk#L28) |
| game/input | [storage.lsrk:77 `gi_cmp`](../game/input/storage.lsrk#L77) |
| game/math | [shader_fns.lsrk:39 `gm_starts`](../game/math/shader_fns.lsrk#L39) |
| gpu/manifest | [bytes.lsrk:53 `gm_cmp`](../gpu/manifest/bytes.lsrk#L53) |
| grants | [sets.lsrk:38 `gr_cmp`](../grants/sets.lsrk#L38), [text.lsrk:38 `gr_starts`](../grants/text.lsrk#L38), [text.lsrk:42 `gr_find`](../grants/text.lsrk#L42) |
| js/admit | [tokens.lsrk:53 `ja_prefix`](../js/admit/tokens.lsrk#L53) |
| js/value | [store.lsrk:35 `jv_cmp`](../js/value/store.lsrk#L35) |
| layout/unit | [audit_text.lsrk:48 `lu_prefix`](../layout/unit/audit_text.lsrk#L48), [audit_text.lsrk:52 `lu_compare`](../layout/unit/audit_text.lsrk#L52), [audit_text.lsrk:65 `lu_find`](../layout/unit/audit_text.lsrk#L65) |
| location | [store.lsrk:69 `loc_find`](../location/store.lsrk#L69) |
| markdown | [base.lsrk:168 `md_starts`](../markdown/base.lsrk#L168), [base.lsrk:184 `md_find`](../markdown/base.lsrk#L184), [json.lsrk:85 `md_compare`](../markdown/json.lsrk#L85) |
| piece-table | [pool.lsrk:26 `pt_cmp`](../piece-table/pool.lsrk#L26) |
| route | [codec.lsrk:114 `rtToken`](../route/codec.lsrk#L114), [values.lsrk:115 `rtCmp`](../route/values.lsrk#L115) |
| session/verify/api | [expect.lsrk:1 `sv_compare`](../session/verify/api/expect.lsrk#L1), [json.lsrk:57 `sv_cmp`](../session/verify/api/json.lsrk#L57) |
| store/api | [bytes.lsrk:28 `sa_compare`](../store/api/bytes.lsrk#L28) |
| store/collection-api | [descriptor.lsrk:14 `ca_starts`](../store/collection-api/descriptor.lsrk#L14), [lib.lsrk:85 `ca_cmp`](../store/collection-api/lib.lsrk#L85) |
| store/faults | [crash.lsrk:44 `sf_compare`](../store/faults/crash.lsrk#L44) |
| store/reader | [core.lsrk:51 `sr_cmp`](../store/reader/core.lsrk#L51) |
| svg-parse | [text.lsrk:37 `svg_find`](../svg-parse/text.lsrk#L37) |
| text/tables | [ucd.lsrk:44 `tt_find`](../text/tables/ucd.lsrk#L44), [ucd.lsrk:62 `tt_starts`](../text/tables/ucd.lsrk#L62) |
| toolchain/api | [json.lsrk:57 `tc_cmp`](../toolchain/api/json.lsrk#L57) |
| trust | [parse.lsrk:16 `trust_find`](../trust/parse.lsrk#L16) |

<a id="family-3"></a>
## UTF-8 validation and scalar decoding (26)

| Crate | File, line and function |
| --- | --- |
| contract/certify-validator | [json.lsrk:100 `cv_utf8`](../contract/certify-validator/json.lsrk#L100) |
| diag | [text.lsrk:2 `dg_width`](../diag/text.lsrk#L2), [text.lsrk:19 `dg_utf`](../diag/text.lsrk#L19) |
| engine/core-eval | [strings.lsrk:10 `ce_scalar`](../engine/core-eval/strings.lsrk#L10), [strings.lsrk:26 `ce_valid`](../engine/core-eval/strings.lsrk#L26) |
| engine/wire | [utf8.lsrk:2 `wire_point`](../engine/wire/utf8.lsrk#L2), [utf8.lsrk:22 `wire_valid`](../engine/wire/utf8.lsrk#L22) |
| filesystem | [bytes.lsrk:113 `fs_utf8`](../filesystem/bytes.lsrk#L113) |
| game/data | [text.lsrk:18 `gd_utf8`](../game/data/text.lsrk#L18) |
| gpu/device | [wire.lsrk:38 `gd_utf8`](../gpu/device/wire.lsrk#L38) |
| gpu/manifest | [bytes.lsrk:60 `gm_utf8`](../gpu/manifest/bytes.lsrk#L60) |
| grants | [text.lsrk:48 `gr_utf8`](../grants/text.lsrk#L48) |
| js/admit | [text.lsrk:25 `ja_width`](../js/admit/text.lsrk#L25), [text.lsrk:32 `ja_utf8`](../js/admit/text.lsrk#L32), [text.lsrk:52 `ja_scalar`](../js/admit/text.lsrk#L52) |
| js/value | [parse.lsrk:159 `jv_width`](../js/value/parse.lsrk#L159) |
| layout/unit | [audit_text.lsrk:11 `lu_utf8`](../layout/unit/audit_text.lsrk#L11) |
| location | [store.lsrk:126 `loc_utf`](../location/store.lsrk#L126), [store.lsrk:143 `loc_valid`](../location/store.lsrk#L143) |
| markdown | [offsets.lsrk:6 `md_decode`](../markdown/offsets.lsrk#L6), [offsets.lsrk:30 `md_valid`](../markdown/offsets.lsrk#L30) |
| model | [text.lsrk:1 `model_valid`](../model/text.lsrk#L1) |
| num | [utf8.lsrk:3 `num_utf8`](../num/utf8.lsrk#L3) |
| piece-table | [text.lsrk:2 `pt_width`](../piece-table/text.lsrk#L2), [text.lsrk:19 `pt_utf`](../piece-table/text.lsrk#L19) |
| plan | [reader.lsrk:4 `plan_utf8`](../plan/reader.lsrk#L4) |
| route | [codec.lsrk:14 `rtUtf`](../route/codec.lsrk#L14), [codec.lsrk:31 `rtValid`](../route/codec.lsrk#L31) |
| session/verify/api | [json.lsrk:100 `sv_utf8`](../session/verify/api/json.lsrk#L100) |
| store/api | [utf8.lsrk:2 `sa_utf8`](../store/api/utf8.lsrk#L2) |
| store/collection-api | [lib.lsrk:97 `ca_utf8`](../store/collection-api/lib.lsrk#L97) |
| store/files | [utf8.lsrk:2 `sf_utf8`](../store/files/utf8.lsrk#L2) |
| store/operation | [wire.lsrk:9 `op_utf8`](../store/operation/wire.lsrk#L9) |
| text/tables | [ucd.lsrk:3 `tt_utf8_width`](../text/tables/ucd.lsrk#L3), [ucd.lsrk:26 `tt_utf8`](../text/tables/ucd.lsrk#L26) |
| toolchain/api | [json.lsrk:100 `tc_utf8`](../toolchain/api/json.lsrk#L100) |

<a id="family-4"></a>
## Decimal integer output (25)

| Crate | File, line and function |
| --- | --- |
| canvas | [seam.lsrk:42 `canvas_digits`](../canvas/seam.lsrk#L42) |
| contract/certify-validator | [writer.lsrk:43 `cv_dec`](../contract/certify-validator/writer.lsrk#L43) |
| delivery | [wire.lsrk:29 `del_decimal`](../delivery/wire.lsrk#L29) |
| diag | [apply.lsrk:41 `dg_decimal`](../diag/apply.lsrk#L41), [pool.lsrk:62 `dg_number`](../diag/pool.lsrk#L62) |
| engine/core-eval | [numbers.lsrk:9 `ce_uint`](../engine/core-eval/numbers.lsrk#L9) |
| filesystem | [bytes.lsrk:84 `fs_decimal`](../filesystem/bytes.lsrk#L84), [reply.lsrk:111 `fs_digits`](../filesystem/reply.lsrk#L111) |
| game/data | [text.lsrk:41 `gd_digits`](../game/data/text.lsrk#L41), [text.lsrk:59 `gd_decimal`](../game/data/text.lsrk#L59) |
| game/durable | [bytes.lsrk:14 `gd_decimal`](../game/durable/bytes.lsrk#L14) |
| gpu/device | [lifecycle.lsrk:55 `gd_dec`](../gpu/device/lifecycle.lsrk#L55) |
| gpu/manifest | [bytes.lsrk:25 `gm_number`](../gpu/manifest/bytes.lsrk#L25) |
| grants | [codec.lsrk:1 `gr_number`](../grants/codec.lsrk#L1) |
| js/value | [store.lsrk:139 `jv_uint`](../js/value/store.lsrk#L139) |
| layout/unit | [audit_output.lsrk:15 `lu_decimal`](../layout/unit/audit_output.lsrk#L15) |
| location | [maps.lsrk:179 `loc_decimal`](../location/maps.lsrk#L179) |
| markdown | [base.lsrk:282 `md_num64`](../markdown/base.lsrk#L282) |
| model | [storage.lsrk:124 `model_num`](../model/storage.lsrk#L124) |
| num | [text.lsrk:1 `num_ascii`](../num/text.lsrk#L1) |
| piece-table | [pool.lsrk:62 `pt_number`](../piece-table/pool.lsrk#L62) |
| route | [codec.lsrk:201 `rtDecimal`](../route/codec.lsrk#L201) |
| session/verify/api | [writer.lsrk:43 `sv_dec`](../session/verify/api/writer.lsrk#L43) |
| store/api | [bytes.lsrk:14 `sa_decimal`](../store/api/bytes.lsrk#L14) |
| store/operation | [schema.lsrk:40 `op_emit`](../store/operation/schema.lsrk#L40) |
| text/typeset | [diagnostic.lsrk:7 `typeset_digits`](../text/typeset/diagnostic.lsrk#L7) |
| toolchain/api | [writer.lsrk:43 `tc_dec`](../toolchain/api/writer.lsrk#L43) |
| trust | [serialize.lsrk:16 `trust_write_num`](../trust/serialize.lsrk#L16) |

<a id="family-5"></a>
## Byte or integer key indexes (24)

| Crate | File, line and function |
| --- | --- |
| contract/certify-validator | [json.lsrk:35 `cv_find`](../contract/certify-validator/json.lsrk#L35) |
| diag | [build.lsrk:58 `dg_find`](../diag/build.lsrk#L58) |
| game/data | [index.lsrk:109 `gd_lookup`](../game/data/index.lsrk#L109) |
| game/durable | [bytes.lsrk:45 `gd_find`](../game/durable/bytes.lsrk#L45) |
| game/input | [events.lsrk:44 `gi_contact_pos`](../game/input/events.lsrk#L44), [index.lsrk:6 `gi_binding`](../game/input/index.lsrk#L6) |
| game/spatial | [shape.lsrk:495 `game_space_probe`](../game/spatial/shape.lsrk#L495) |
| gpu/device | [table.lsrk:31 `gd_map`](../gpu/device/table.lsrk#L31), [table.lsrk:46 `gd_find`](../gpu/device/table.lsrk#L46), [table.lsrk:56 `gd_lookup`](../gpu/device/table.lsrk#L56) |
| js/value | [plan.lsrk:122 `jv_find`](../js/value/plan.lsrk#L122), [store.lsrk:46 `jv_get`](../js/value/store.lsrk#L46) |
| kernel/schema | [build/rows.lsrk:51 `sc_locate`](../kernel/schema/build/rows.lsrk#L51), [build/rows.lsrk:124 `sc_find`](../kernel/schema/build/rows.lsrk#L124) |
| layout/unit | [audit_table.lsrk:34 `lu_entry`](../layout/unit/audit_table.lsrk#L34), [audit_table.lsrk:42 `lu_group`](../layout/unit/audit_table.lsrk#L42) |
| location | [maps.lsrk:31 `loc_lookup`](../location/maps.lsrk#L31) |
| markdown | [style.lsrk:3 `md_note`](../markdown/style.lsrk#L3) |
| model | [storage.lsrk:42 `model_find`](../model/storage.lsrk#L42), [storage.lsrk:63 `model_set`](../model/storage.lsrk#L63) |
| piece-table | [rows.lsrk:119 `pt_lookup`](../piece-table/rows.lsrk#L119) |
| route | [values.lsrk:197 `rtLower`](../route/values.lsrk#L197), [values.lsrk:216 `rtInsert`](../route/values.lsrk#L216) |
| scene | [presented_stack.lsrk:6 `scene_position`](../scene/presented_stack.lsrk#L6), [presented_stack.lsrk:19 `scene_index`](../scene/presented_stack.lsrk#L19) |
| sdui/wire | [names.lsrk:10 `sw_lookup`](../sdui/wire/names.lsrk#L10) |
| session/verify/api | [json.lsrk:35 `sv_find`](../session/verify/api/json.lsrk#L35) |
| store/api | [bytes.lsrk:45 `sa_find`](../store/api/bytes.lsrk#L45) |
| store/collection-api | [ordered.lsrk:3 `ca_map`](../store/collection-api/ordered.lsrk#L3), [ordered.lsrk:15 `ca_search`](../store/collection-api/ordered.lsrk#L15), [ordered.lsrk:49 `ca_find`](../store/collection-api/ordered.lsrk#L49), [schema.lsrk:61 `ca_slot`](../store/collection-api/schema.lsrk#L61), [source.lsrk:87 `ca_remember`](../store/collection-api/source.lsrk#L87) |
| store/faults | [disk.lsrk:17 `sf_find`](../store/faults/disk.lsrk#L17) |
| store/memory | [registry.lsrk:63 `sm_find`](../store/memory/registry.lsrk#L63), [registry.lsrk:72 `sm_location`](../store/memory/registry.lsrk#L72) |
| store/reader | [core.lsrk:68 `sr_put`](../store/reader/core.lsrk#L68) |
| toolchain/api | [json.lsrk:35 `tc_find`](../toolchain/api/json.lsrk#L35) |

<a id="family-6"></a>
## Whitespace scanning (19)

| Crate | File, line and function |
| --- | --- |
| contract/syntax | [lex/literals.lsrk:40 `cs_white`](../contract/syntax/lex/literals.lsrk#L40), [lex/literals.lsrk:45 `cs_trim_end`](../contract/syntax/lex/literals.lsrk#L45) |
| diag | [build.lsrk:1 `dg_trim`](../diag/build.lsrk#L1), [parse.lsrk:1 `dg_space`](../diag/parse.lsrk#L1) |
| engine/core-eval | [native_props.lsrk:1 `ce_ws`](../engine/core-eval/native_props.lsrk#L1) |
| engine/stdlib | [text.lsrk:2 `stdlib_space`](../engine/stdlib/text.lsrk#L2) |
| game/input | [parser.lsrk:3 `gi_space_width`](../game/input/parser.lsrk#L3) |
| game/math | [shaders/expand.lsrk:10 `gm_space_end`](../game/math/shaders/expand.lsrk#L10) |
| grants | [json.lsrk:8 `gr_json_ws`](../grants/json.lsrk#L8), [text.lsrk:78 `gr_space`](../grants/text.lsrk#L78) |
| js/value | [parse.lsrk:7 `jv_space`](../js/value/parse.lsrk#L7) |
| kernel/schema | [common.lsrk:16 `sc_space`](../kernel/schema/common.lsrk#L16), [common.lsrk:53 `sc_ws_width`](../kernel/schema/common.lsrk#L53) |
| layout/unit | [distribution.lsrk:46 `lu_space`](../layout/unit/distribution.lsrk#L46) |
| location | [identity.lsrk:2 `loc_space`](../location/identity.lsrk#L2) |
| markdown | [base.lsrk:139 `md_space`](../markdown/base.lsrk#L139), [base.lsrk:196 `md_ws`](../markdown/base.lsrk#L196), [json.lsrk:143 `md_white`](../markdown/json.lsrk#L143) |
| model | [storage.lsrk:141 `model_space`](../model/storage.lsrk#L141), [text.lsrk:23 `model_white`](../model/text.lsrk#L23) |
| piece-table | [parse.lsrk:1 `pt_space`](../piece-table/parse.lsrk#L1), [rows.lsrk:1 `pt_blank`](../piece-table/rows.lsrk#L1) |
| route | [codec.lsrk:107 `rtSpace`](../route/codec.lsrk#L107) |
| scene | [reorder_payload.lsrk:7 `scene_space`](../scene/reorder_payload.lsrk#L7), [walk_stub.lsrk:8 `scene_ascii_space`](../scene/walk_stub.lsrk#L8), [walk_stub.lsrk:12 `scene_blank`](../scene/walk_stub.lsrk#L12) |
| store/operation | [schema.lsrk:3 `op_space`](../store/operation/schema.lsrk#L3) |
| svg-parse | [build.lsrk:3 `svg_blank`](../svg-parse/build.lsrk#L3), [text.lsrk:7 `svg_ws`](../svg-parse/text.lsrk#L7) |
| text/tables | [ucd.lsrk:50 `tt_space`](../text/tables/ucd.lsrk#L50) |

<a id="family-7"></a>
## Other byte cursors and integer codecs (18)

| Crate | File, line and function |
| --- | --- |
| canvas | [list.lsrk:31 `canvas_bits`](../canvas/list.lsrk#L31) |
| contract/certify-validator | [writer.lsrk:7 `cv_byte`](../contract/certify-validator/writer.lsrk#L7) |
| game/data | [codec.lsrk:19 `gd_take`](../game/data/codec.lsrk#L19), [codec.lsrk:48 `gd_read`](../game/data/codec.lsrk#L48), [codec.lsrk:109 `gd_put`](../game/data/codec.lsrk#L109) |
| game/durable | [bytes.lsrk:8 `gd_word`](../game/durable/bytes.lsrk#L8) |
| game/host | [bytes.lsrk:1 `gh_put`](../game/host/bytes.lsrk#L1) |
| gpu/device | [wire.lsrk:18 `gd_word`](../gpu/device/wire.lsrk#L18), [wire.lsrk:22 `gd_put`](../gpu/device/wire.lsrk#L22) |
| gpu/manifest | [bytes.lsrk:18 `gm_put`](../gpu/manifest/bytes.lsrk#L18) |
| js/value | [codec.lsrk:2 `jv_read`](../js/value/codec.lsrk#L2), [codec.lsrk:11 `jv_le`](../js/value/codec.lsrk#L11) |
| location | [restore.lsrk:13 `loc_emit_num`](../location/restore.lsrk#L13), [restore.lsrk:96 `loc_read_num`](../location/restore.lsrk#L96) |
| num | [writer.lsrk:12 `num_byte`](../num/writer.lsrk#L12), [writer.lsrk:16 `num_bytes`](../num/writer.lsrk#L16) |
| plan | [reader.lsrk:48 `plan_reader_reserve`](../plan/reader.lsrk#L48), [writer.lsrk:17 `plan_writer_bytes`](../plan/writer.lsrk#L17), [writer.lsrk:60 `plan_writer_string`](../plan/writer.lsrk#L60), [writer.lsrk:87 `plan_reader_string`](../plan/writer.lsrk#L87) |
| scene | [exgl.lsrk:4 `scene_put32`](../scene/exgl.lsrk#L4) |
| session/verify/api | [writer.lsrk:7 `sv_byte`](../session/verify/api/writer.lsrk#L7) |
| store/api | [bytes.lsrk:8 `sa_word`](../store/api/bytes.lsrk#L8) |
| store/faults | [disk.lsrk:5 `sf_num`](../store/faults/disk.lsrk#L5) |
| store/operation | [sha256.lsrk:135 `op_number`](../store/operation/sha256.lsrk#L135), [wire.lsrk:38 `op_u16`](../store/operation/wire.lsrk#L38) |
| store/reader | [selector.lsrk:22 `sr_word`](../store/reader/selector.lsrk#L22) |
| toolchain/api | [writer.lsrk:7 `tc_byte`](../toolchain/api/writer.lsrk#L7) |

<a id="family-8"></a>
## Decimal integer input (17)

| Crate | File, line and function |
| --- | --- |
| contract/certify-validator | [json.lsrk:92 `cv_num`](../contract/certify-validator/json.lsrk#L92), [writer.lsrk:116 `cv_uint`](../contract/certify-validator/writer.lsrk#L116) |
| diag | [parse.lsrk:19 `dg_integer`](../diag/parse.lsrk#L19) |
| engine/core-eval | [locale.lsrk:36 `ce_parse_uint`](../engine/core-eval/locale.lsrk#L36) |
| filesystem | [json.lsrk:147 `fs_uint`](../filesystem/json.lsrk#L147) |
| game/input | [parser.lsrk:30 `gi_player`](../game/input/parser.lsrk#L30) |
| grants | [json.lsrk:158 `gr_unsigned`](../grants/json.lsrk#L158), [local.lsrk:29 `gr_v4`](../grants/local.lsrk#L29) |
| js/value | [index.lsrk:6 `jv_array_index`](../js/value/index.lsrk#L6) |
| kernel/schema | [build/rows.lsrk:37 `sc_nat`](../kernel/schema/build/rows.lsrk#L37), [fonts.lsrk:76 `sc_feature_word`](../kernel/schema/fonts.lsrk#L76) |
| layout/unit | [audit_table.lsrk:56 `lu_parse_counts`](../layout/unit/audit_table.lsrk#L56), [audit_text.lsrk:87 `lu_natural`](../layout/unit/audit_text.lsrk#L87) |
| location | [maps.lsrk:153 `loc_number_ok`](../location/maps.lsrk#L153), [maps.lsrk:169 `loc_number`](../location/maps.lsrk#L169) |
| model | [text.lsrk:91 `model_number`](../model/text.lsrk#L91) |
| piece-table | [parse.lsrk:19 `pt_integer`](../piece-table/parse.lsrk#L19) |
| route | [codec.lsrk:123 `rtParse`](../route/codec.lsrk#L123) |
| session/verify/api | [json.lsrk:92 `sv_num`](../session/verify/api/json.lsrk#L92), [writer.lsrk:116 `sv_uint`](../session/verify/api/writer.lsrk#L116) |
| store/operation | [schema.lsrk:26 `op_decimal`](../store/operation/schema.lsrk#L26) |
| toolchain/api | [json.lsrk:92 `tc_num`](../toolchain/api/json.lsrk#L92), [update.lsrk:6 `tc_number_part`](../toolchain/api/update.lsrk#L6), [writer.lsrk:116 `tc_uint`](../toolchain/api/writer.lsrk#L116) |
| trust | [origin.lsrk:16 `trust_ipv4`](../trust/origin.lsrk#L16), [origin.lsrk:101 `trust_valid_origin_url`](../trust/origin.lsrk#L101), [parse.lsrk:84 `trust_decimal`](../trust/parse.lsrk#L84) |

<a id="family-9"></a>
## JSON tokens and readers (16)

| Crate | File, line and function |
| --- | --- |
| canvas | [seam.lsrk:109 `canvas_eat`](../canvas/seam.lsrk#L109), [seam.lsrk:129 `canvas_escape`](../canvas/seam.lsrk#L129), [seam.lsrk:161 `canvas_string`](../canvas/seam.lsrk#L161), [seam.lsrk:192 `canvas_array`](../canvas/seam.lsrk#L192) |
| contract/certify-validator | [json.lsrk:138 `cv_unescape`](../contract/certify-validator/json.lsrk#L138), [json.lsrk:212 `cv_number`](../contract/certify-validator/json.lsrk#L212), [json.lsrk:234 `cv_parse`](../contract/certify-validator/json.lsrk#L234) |
| engine/core-eval | [native_props.lsrk:22 `ce_json_str`](../engine/core-eval/native_props.lsrk#L22), [native_props.lsrk:64 `ce_json_num`](../engine/core-eval/native_props.lsrk#L64), [native_props.lsrk:86 `ce_json_skip`](../engine/core-eval/native_props.lsrk#L86), [native_props.lsrk:141 `ce_json_get`](../engine/core-eval/native_props.lsrk#L141) |
| engine/style/api | [json.lsrk:53 `style_string`](../engine/style/api/json.lsrk#L53), [json.lsrk:94 `style_atom`](../engine/style/api/json.lsrk#L94), [json.lsrk:115 `style_parse`](../engine/style/api/json.lsrk#L115) |
| filesystem | [json.lsrk:101 `fs_string`](../filesystem/json.lsrk#L101), [json.lsrk:157 `fs_number`](../filesystem/json.lsrk#L157), [json.lsrk:185 `fs_parse`](../filesystem/json.lsrk#L185) |
| grants | [codec.lsrk:65 `gr_unquote`](../grants/codec.lsrk#L65), [json.lsrk:58 `gr_json_number`](../grants/json.lsrk#L58), [json.lsrk:81 `gr_json`](../grants/json.lsrk#L81) |
| js/value | [parse.lsrk:25 `jv_read_number`](../js/value/parse.lsrk#L25), [parse.lsrk:126 `jv_escape`](../js/value/parse.lsrk#L126), [parse.lsrk:183 `jv_string`](../js/value/parse.lsrk#L183) |
| kernel/schema | [build/json.lsrk:10 `sc_json_string`](../kernel/schema/build/json.lsrk#L10), [build/json.lsrk:84 `sc_compile`](../kernel/schema/build/json.lsrk#L84) |
| markdown | [json.lsrk:26 `md_read_string`](../markdown/json.lsrk#L26) |
| model | [serde.lsrk:36 `model_escape`](../model/serde.lsrk#L36), [serde.lsrk:60 `model_string`](../model/serde.lsrk#L60), [serde.lsrk:216 `model_serde`](../model/serde.lsrk#L216) |
| route | [codec.lsrk:66 `rtQuoted`](../route/codec.lsrk#L66), [codec.lsrk:123 `rtParse`](../route/codec.lsrk#L123) |
| scene | [reorder_payload.lsrk:52 `scene_json_string`](../scene/reorder_payload.lsrk#L52) |
| session/verify/api | [json.lsrk:138 `sv_unescape`](../session/verify/api/json.lsrk#L138), [json.lsrk:212 `sv_number`](../session/verify/api/json.lsrk#L212), [json.lsrk:234 `sv_parse`](../session/verify/api/json.lsrk#L234) |
| store/operation | [schema.lsrk:6 `op_skip`](../store/operation/schema.lsrk#L6), [schema.lsrk:14 `op_match`](../store/operation/schema.lsrk#L14), [schema.lsrk:60 `op_schema`](../store/operation/schema.lsrk#L60) |
| svg-parse | [build.lsrk:8 `svg_quoted`](../svg-parse/build.lsrk#L8), [build.lsrk:23 `svg_skip_value`](../svg-parse/build.lsrk#L23), [build.lsrk:38 `svg_key`](../svg-parse/build.lsrk#L38), [build.lsrk:72 `svg_table`](../svg-parse/build.lsrk#L72) |
| toolchain/api | [json.lsrk:138 `tc_unescape`](../toolchain/api/json.lsrk#L138), [json.lsrk:212 `tc_number`](../toolchain/api/json.lsrk#L212), [json.lsrk:234 `tc_parse`](../toolchain/api/json.lsrk#L234) |

<a id="family-10"></a>
## UTF-8 scalar emission (15)

| Crate | File, line and function |
| --- | --- |
| contract/certify-validator | [json.lsrk:138 `cv_unescape`](../contract/certify-validator/json.lsrk#L138) |
| diag | [pool.lsrk:120 `dg_scalar`](../diag/pool.lsrk#L120) |
| engine/core-eval | [strings.lsrk:102 `ce_emit`](../engine/core-eval/strings.lsrk#L102) |
| filesystem | [json.lsrk:80 `fs_scalar`](../filesystem/json.lsrk#L80) |
| grants | [codec.lsrk:34 `gr_utf8_put`](../grants/codec.lsrk#L34) |
| js/admit | [text.lsrk:62 `ja_encode`](../js/admit/text.lsrk#L62) |
| js/value | [parse.lsrk:113 `jv_scalar`](../js/value/parse.lsrk#L113) |
| kernel/schema | [build/json.lsrk:10 `sc_json_string`](../kernel/schema/build/json.lsrk#L10) |
| markdown | [json.lsrk:4 `md_utf`](../markdown/json.lsrk#L4) |
| num | [writer.lsrk:34 `num_char`](../num/writer.lsrk#L34) |
| piece-table | [pool.lsrk:120 `pt_scalar`](../piece-table/pool.lsrk#L120) |
| route | [codec.lsrk:42 `rtCode`](../route/codec.lsrk#L42) |
| scene | [reorder_payload.lsrk:31 `scene_emit_scalar`](../scene/reorder_payload.lsrk#L31) |
| session/verify/api | [json.lsrk:138 `sv_unescape`](../session/verify/api/json.lsrk#L138) |
| toolchain/api | [json.lsrk:138 `tc_unescape`](../toolchain/api/json.lsrk#L138) |

<a id="family-11"></a>
## ASCII classification and case (14)

| Crate | File, line and function |
| --- | --- |
| cli/governs | [cite.lsrk:1 `gv_digit`](../cli/governs/cite.lsrk#L1) |
| color | [named.lsrk:3 `color_lower`](../color/named.lsrk#L3), [syntax.lsrk:1 `color_digit`](../color/syntax.lsrk#L1) |
| contract/syntax | [lex/text.lsrk:18 `cs_digit`](../contract/syntax/lex/text.lsrk#L18) |
| delivery | [faults.lsrk:2 `del_contains_folded`](../delivery/faults.lsrk#L2) |
| game/input | [control.lsrk:80 `gi_lower`](../game/input/control.lsrk#L80), [control.lsrk:84 `gi_case`](../game/input/control.lsrk#L84) |
| game/math | [shader_fns.lsrk:32 `gm_digit`](../game/math/shader_fns.lsrk#L32) |
| grants | [text.lsrk:3 `gr_lower`](../grants/text.lsrk#L3), [text.lsrk:13 `gr_digit`](../grants/text.lsrk#L13) |
| js/value | [parse.lsrk:22 `jv_digit`](../js/value/parse.lsrk#L22) |
| kernel/schema | [common.lsrk:6 `sc_lower`](../kernel/schema/common.lsrk#L6), [common.lsrk:19 `sc_digit`](../kernel/schema/common.lsrk#L19) |
| layout/unit | [audit_text.lsrk:81 `lu_digit`](../layout/unit/audit_text.lsrk#L81) |
| location | [store.lsrk:76 `loc_lower`](../location/store.lsrk#L76), [store.lsrk:114 `loc_digit`](../location/store.lsrk#L114) |
| markdown | [base.lsrk:123 `md_digit`](../markdown/base.lsrk#L123), [base.lsrk:149 `md_lower`](../markdown/base.lsrk#L149) |
| toolchain/api | [core.lsrk:1 `tc_lower`](../toolchain/api/core.lsrk#L1) |
| trust | [origin.lsrk:2 `trust_digit`](../trust/origin.lsrk#L2) |

<a id="family-12"></a>
## JSON quotes and writers (12)

| Crate | File, line and function |
| --- | --- |
| contract/certify-validator | [writer.lsrk:7 `cv_byte`](../contract/certify-validator/writer.lsrk#L7), [writer.lsrk:60 `cv_quote`](../contract/certify-validator/writer.lsrk#L60), [writer.lsrk:65 `cv_string`](../contract/certify-validator/writer.lsrk#L65), [writer.lsrk:80 `cv_json`](../contract/certify-validator/writer.lsrk#L80) |
| diag | [json.lsrk:156 `dg_quote`](../diag/json.lsrk#L156), [json.lsrk:185 `dg_json`](../diag/json.lsrk#L185) |
| engine/core-eval | [record.lsrk:5 `ce_quote`](../engine/core-eval/record.lsrk#L5) |
| filesystem | [reply.lsrk:78 `fs_quote`](../filesystem/reply.lsrk#L78), [reply.lsrk:126 `fs_emit`](../filesystem/reply.lsrk#L126) |
| gpu/device | [javascript.lsrk:3 `gd_json`](../gpu/device/javascript.lsrk#L3) |
| js/value | [json.lsrk:1 `jv_quote`](../js/value/json.lsrk#L1), [json.lsrk:85 `jv_json`](../js/value/json.lsrk#L85) |
| markdown | [wire.lsrk:28 `md_json`](../markdown/wire.lsrk#L28) |
| model | [serde.lsrk:87 `model_quote`](../model/serde.lsrk#L87) |
| route | [codec.lsrk:213 `rtQuote`](../route/codec.lsrk#L213), [codec.lsrk:229 `rtJson`](../route/codec.lsrk#L229) |
| sdui/wire | [vocab.lsrk:4 `sw_escape`](../sdui/wire/vocab.lsrk#L4) |
| session/verify/api | [writer.lsrk:7 `sv_byte`](../session/verify/api/writer.lsrk#L7), [writer.lsrk:60 `sv_quote`](../session/verify/api/writer.lsrk#L60), [writer.lsrk:65 `sv_string`](../session/verify/api/writer.lsrk#L65), [writer.lsrk:80 `sv_json`](../session/verify/api/writer.lsrk#L80) |
| toolchain/api | [writer.lsrk:7 `tc_byte`](../toolchain/api/writer.lsrk#L7), [writer.lsrk:60 `tc_quote`](../toolchain/api/writer.lsrk#L60), [writer.lsrk:65 `tc_string`](../toolchain/api/writer.lsrk#L65), [writer.lsrk:80 `tc_json`](../toolchain/api/writer.lsrk#L80) |

<a id="family-13"></a>
## Binary search and ordered insertion (11)

| Crate | File, line and function |
| --- | --- |
| game/input | [events.lsrk:44 `gi_contact_pos`](../game/input/events.lsrk#L44), [index.lsrk:6 `gi_binding`](../game/input/index.lsrk#L6), [index.lsrk:21 `gi_find_target`](../game/input/index.lsrk#L21) |
| gpu/manifest | [quote.lsrk:5 `gm_escape`](../gpu/manifest/quote.lsrk#L5) |
| js/admit | [text.lsrk:2 `ja_class`](../js/admit/text.lsrk#L2) |
| layout/unit | [audit_table.lsrk:165 `lu_by_item`](../layout/unit/audit_table.lsrk#L165) |
| markdown | [base.lsrk:304 `md_to8`](../markdown/base.lsrk#L304), [inline.lsrk:65 `md_punctuation`](../markdown/inline.lsrk#L65) |
| route | [values.lsrk:197 `rtLower`](../route/values.lsrk#L197) |
| store/collection-api | [ordered.lsrk:15 `ca_search`](../store/collection-api/ordered.lsrk#L15) |
| store/faults | [crash.lsrk:67 `sf_insert_image`](../store/faults/crash.lsrk#L67) |
| store/reader | [core.lsrk:68 `sr_put`](../store/reader/core.lsrk#L68) |
| text/typeset | [diagnostic.lsrk:22 `typeset_quote`](../text/typeset/diagnostic.lsrk#L22), [flow.lsrk:36 `typeset_index`](../text/typeset/flow.lsrk#L36), [law.lsrk:47 `typeset_holder`](../text/typeset/law.lsrk#L47) |
| toolchain/api | [unicode.lsrk:2 `tc_escaped`](../toolchain/api/unicode.lsrk#L2) |

<a id="family-14"></a>
## Sorting (11)

| Crate | File, line and function |
| --- | --- |
| engine/core-eval | [lists.lsrk:92 `ce_sort`](../engine/core-eval/lists.lsrk#L92) |
| filesystem | [directory.lsrk:230 `fs_sorted`](../filesystem/directory.lsrk#L230) |
| game/data | [index.lsrk:241 `gd_sort`](../game/data/index.lsrk#L241) |
| game/host | [queue.lsrk:84 `gh_sort`](../game/host/queue.lsrk#L84) |
| grants | [json.lsrk:48 `gr_sort_values`](../grants/json.lsrk#L48) |
| js/value | [store.lsrk:105 `jv_sort`](../js/value/store.lsrk#L105) |
| layout/shapes | [polygon.lsrk:141 `sh_order`](../layout/shapes/polygon.lsrk#L141), [spans.lsrk:39 `sh_sort`](../layout/shapes/spans.lsrk#L39) |
| layout/unit | [audit_table.lsrk:165 `lu_by_item`](../layout/unit/audit_table.lsrk#L165) |
| route | [values.lsrk:232 `rtSorted`](../route/values.lsrk#L232) |
| scene | [entry_index.lsrk:14 `scene_ordered_entries`](../scene/entry_index.lsrk#L14) |
| text/typeset | [flow.lsrk:53 `typeset_sort`](../text/typeset/flow.lsrk#L53) |

<a id="family-15"></a>
## Sticky readers and writers (9)

| Crate | File, line and function |
| --- | --- |
| diag | [apply.lsrk:7 `dg_part`](../diag/apply.lsrk#L7), [apply.lsrk:21 `dg_size`](../diag/apply.lsrk#L21), [apply.lsrk:32 `dg_patch`](../diag/apply.lsrk#L32), [pool.lsrk:39 `dg_byte`](../diag/pool.lsrk#L39), [pool.lsrk:48 `dg_put`](../diag/pool.lsrk#L48) |
| engine/core-eval | [strings.lsrk:68 `ce_byte`](../engine/core-eval/strings.lsrk#L68), [strings.lsrk:80 `ce_copy`](../engine/core-eval/strings.lsrk#L80) |
| filesystem | [bytes.lsrk:35 `fs_space`](../filesystem/bytes.lsrk#L35), [json.lsrk:6 `fs_put`](../filesystem/json.lsrk#L6) |
| gpu/manifest | [reader.lsrk:3 `gm_take`](../gpu/manifest/reader.lsrk#L3), [reader.lsrk:37 `gm_room`](../gpu/manifest/reader.lsrk#L37) |
| piece-table | [pool.lsrk:39 `pt_byte`](../piece-table/pool.lsrk#L39), [pool.lsrk:48 `pt_put`](../piece-table/pool.lsrk#L48) |
| plan | [reader.lsrk:73 `plan_sticky_fail`](../plan/reader.lsrk#L73), [reader.lsrk:84 `plan_reader_bytes`](../plan/reader.lsrk#L84), [reader.lsrk:98 `plan_reader_word`](../plan/reader.lsrk#L98), [writer.lsrk:26 `plan_writer_word`](../plan/writer.lsrk#L26) |
| sdui/wire | [base.lsrk:6 `sw_error`](../sdui/wire/base.lsrk#L6), [base.lsrk:10 `sw_byte`](../sdui/wire/base.lsrk#L10), [base.lsrk:17 `sw_put`](../sdui/wire/base.lsrk#L17), [base.lsrk:22 `sw_read`](../sdui/wire/base.lsrk#L22) |
| store/collection-api | [wire.lsrk:6 `ca_get_int`](../store/collection-api/wire.lsrk#L6), [wire.lsrk:39 `ca_write_int`](../store/collection-api/wire.lsrk#L39) |
| vector | [record.lsrk:30 `vector_get`](../vector/record.lsrk#L30), [record.lsrk:51 `vector_put`](../vector/record.lsrk#L51) |

<a id="family-16"></a>
## SHA-256 (7)

| Crate | File, line and function |
| --- | --- |
| diag | [sha.lsrk:11 `dg_sha256_compress`](../diag/sha.lsrk#L11), [sha.lsrk:80 `dg_sha256_init_state`](../diag/sha.lsrk#L80), [sha.lsrk:93 `dg_sha256_prefixed`](../diag/sha.lsrk#L93), [sha.lsrk:156 `dg_sha256_digest`](../diag/sha.lsrk#L156) |
| filesystem | [codec.lsrk:68 `fs_compress`](../filesystem/codec.lsrk#L68), [codec.lsrk:113 `fs_sha`](../filesystem/codec.lsrk#L113) |
| gpu/manifest | [digest.lsrk:3 `gm_digest`](../gpu/manifest/digest.lsrk#L3), [hash.lsrk:11 `gm_init`](../gpu/manifest/hash.lsrk#L11), [hash.lsrk:22 `gm_compress`](../gpu/manifest/hash.lsrk#L22), [hash.lsrk:93 `gm_hash`](../gpu/manifest/hash.lsrk#L93), [hash.lsrk:107 `gm_sha256`](../gpu/manifest/hash.lsrk#L107) |
| grants | [sha256.lsrk:3 `gr_sha_init`](../grants/sha256.lsrk#L3), [sha256.lsrk:174 `gr_sha256`](../grants/sha256.lsrk#L174) |
| kernel/schema | [build/digest.lsrk:5 `sc_ror`](../kernel/schema/build/digest.lsrk#L5), [build/digest.lsrk:8 `sc_swap`](../kernel/schema/build/digest.lsrk#L8), [build/digest.lsrk:12 `sc_sha`](../kernel/schema/build/digest.lsrk#L12) |
| store/collection-api | [digest.lsrk:7 `ca_start`](../store/collection-api/digest.lsrk#L7), [digest.lsrk:19 `ca_block`](../store/collection-api/digest.lsrk#L19), [digest.lsrk:65 `ca_finish_hash`](../store/collection-api/digest.lsrk#L65), [digest.lsrk:78 `ca_digest_id`](../store/collection-api/digest.lsrk#L78) |
| store/operation | [sha256.lsrk:5 `op_init`](../store/operation/sha256.lsrk#L5), [sha256.lsrk:18 `op_compress`](../store/operation/sha256.lsrk#L18), [sha256.lsrk:145 `op_final`](../store/operation/sha256.lsrk#L145), [sha256.lsrk:156 `op_sha`](../store/operation/sha256.lsrk#L156) |

<a id="family-17"></a>
## FNV-1a and word variants (6)

| Crate | File, line and function |
| --- | --- |
| game/data | [digest.lsrk:127 `gd_fnv`](../game/data/digest.lsrk#L127), [digest.lsrk:160 `gd_fnv1a`](../game/data/digest.lsrk#L160) |
| gpu/device | [wire.lsrk:29 `gd_checksum`](../gpu/device/wire.lsrk#L29) |
| js/value | [layout.lsrk:13 `jv_hash`](../js/value/layout.lsrk#L13), [layout.lsrk:16 `jv_hash_word`](../js/value/layout.lsrk#L16) |
| model | [instance.lsrk:1 `model_mix`](../model/instance.lsrk#L1), [instance.lsrk:5 `model_mix_int`](../model/instance.lsrk#L5), [instance.lsrk:13 `model_owner_key`](../model/instance.lsrk#L13) |
| sdui/wire | [codec.lsrk:2 `sw_skeleton_id`](../sdui/wire/codec.lsrk#L2) |
| store/collection-api | [evolution.lsrk:37 `ca_mix`](../store/collection-api/evolution.lsrk#L37), [evolution.lsrk:43 `ca_shape_digest`](../store/collection-api/evolution.lsrk#L43), [source.lsrk:87 `ca_remember`](../store/collection-api/source.lsrk#L87) |

<a id="family-18"></a>
## Float input and decimal conversion (5)

| Crate | File, line and function |
| --- | --- |
| engine/core-eval | [decimal.lsrk:270 `ce_dec_read_decimal`](../engine/core-eval/decimal.lsrk#L270) |
| engine/stdlib | [decimal.lsrk:3 `stdlib_long`](../engine/stdlib/decimal.lsrk#L3), [decimal.lsrk:56 `stdlib_decimal`](../engine/stdlib/decimal.lsrk#L56), [number.lsrk:68 `stdlib_parse_number`](../engine/stdlib/number.lsrk#L68) |
| js/value | [decimal.lsrk:268 `jv_read_decimal`](../js/value/decimal.lsrk#L268) |
| num | [decimal.lsrk:268 `num_read_decimal`](../num/decimal.lsrk#L268) |
| store/collection-api | [number.lsrk:161 `ca_convert_number`](../store/collection-api/number.lsrk#L161) |

<a id="family-19"></a>
## Bit sets (4)

| Crate | File, line and function |
| --- | --- |
| gpu/device | [table.lsrk:21 `gd_contains`](../gpu/device/table.lsrk#L21) |
| gpu/manifest | [metal.lsrk:51 `gm_insert`](../gpu/manifest/metal.lsrk#L51) |
| kernel/schema | [vocabulary.lsrk:82 `sc_has`](../kernel/schema/vocabulary.lsrk#L82), [vocabulary.lsrk:86 `sc_set`](../kernel/schema/vocabulary.lsrk#L86) |
| scene | [revision.lsrk:4 `scene_table_bit`](../scene/revision.lsrk#L4) |

<a id="family-20"></a>
## Float output (4)

| Crate | File, line and function |
| --- | --- |
| engine/core-eval | [numbers.lsrk:136 `ce_number`](../engine/core-eval/numbers.lsrk#L136) |
| js/value | [number.lsrk:3 `jv_float_text`](../js/value/number.lsrk#L3), [number.lsrk:92 `jv_num_text`](../js/value/number.lsrk#L92) |
| num | [js.lsrk:10 `num_js`](../num/js.lsrk#L10), [text.lsrk:71 `num_float`](../num/text.lsrk#L71) |
| sdui/wire | [decimal.lsrk:114 `sw_json_number`](../sdui/wire/decimal.lsrk#L114), [format.lsrk:3 `sw_digits`](../sdui/wire/format.lsrk#L3) |

<a id="family-21"></a>
## SplitMix (3)

| Crate | File, line and function |
| --- | --- |
| engine/api | [reply_authority.lsrk:18 `ea_generation`](../engine/api/reply_authority.lsrk#L18) |
| game/core | [base/chance.lsrk:6 `gc_mix`](../game/core/base/chance.lsrk#L6) |
| store/conformance | [generate.lsrk:5 `sc_pick`](../store/conformance/generate.lsrk#L5) |

<a id="family-22"></a>
## Base64 (2)

| Crate | File, line and function |
| --- | --- |
| canvas | [seam.lsrk:3 `canvas_decode`](../canvas/seam.lsrk#L3), [seam.lsrk:90 `canvas_base64_decode`](../canvas/seam.lsrk#L90) |
| filesystem | [codec.lsrk:4 `fs_b64`](../filesystem/codec.lsrk#L4), [codec.lsrk:12 `fs_decode`](../filesystem/codec.lsrk#L12), [codec.lsrk:41 `fs_encode`](../filesystem/codec.lsrk#L41) |

<a id="family-23"></a>
## CRC-32 variants (2)

| Crate | File, line and function |
| --- | --- |
| store/reader | [core.lsrk:40 `sr_crc`](../store/reader/core.lsrk#L40), [selector.lsrk:7 `sr_step`](../store/reader/selector.lsrk#L7), [selector.lsrk:15 `sr_checksum`](../store/reader/selector.lsrk#L15) |
| store/web | [A/crc.lsrk:7 `sw_crc_update`](../store/web/A/crc.lsrk#L7), [A/crc.lsrk:17 `sw_crc32`](../store/web/A/crc.lsrk#L17), [A/crc.lsrk:23 `sw_checksum`](../store/web/A/crc.lsrk#L23) |

<a id="family-24"></a>
## Folded visit hash (1)

| Crate | File, line and function |
| --- | --- |
| scene | [presented_stack.lsrk:6 `scene_position`](../scene/presented_stack.lsrk#L6) |

<a id="family-25"></a>
## FxHash (1)

| Crate | File, line and function |
| --- | --- |
| kernel/schema | [enums.lsrk:9 `sc_hash_word`](../kernel/schema/enums.lsrk#L9), [enums.lsrk:13 `sc_hash_bytes`](../kernel/schema/enums.lsrk#L13) |

<a id="family-26"></a>
## LZ hash (1)

| Crate | File, line and function |
| --- | --- |
| game/core | [base/lz.lsrk:23 `gc_lz_hash`](../game/core/base/lz.lsrk#L23) |

<a id="family-27"></a>
## Modified MD5 for DXBC (1)

| Crate | File, line and function |
| --- | --- |
| gpu/manifest | [checksum.lsrk:37 `gm_checksum`](../gpu/manifest/checksum.lsrk#L37) |

<a id="family-28"></a>
## Multiply then xor (1)

| Crate | File, line and function |
| --- | --- |
| markdown | [style.lsrk:3 `md_note`](../markdown/style.lsrk#L3) |

<a id="family-29"></a>
## Percent encoding and decoding (1)

| Crate | File, line and function |
| --- | --- |
| location | [url.lsrk:2 `loc_escape_byte`](../location/url.lsrk#L2), [url.lsrk:18 `loc_escaped`](../location/url.lsrk#L18), [url.lsrk:31 `loc_encode`](../location/url.lsrk#L31), [url.lsrk:48 `loc_decode`](../location/url.lsrk#L48), [url.lsrk:110 `loc_encode_fragment`](../location/url.lsrk#L110) |

<a id="family-30"></a>
## SHA-512 (1)

| Crate | File, line and function |
| --- | --- |
| data/crypto | [sha512.lsrk:52 `crypto_sha512`](../data/crypto/sha512.lsrk#L52) |

<a id="family-31"></a>
## SipHash (1)

| Crate | File, line and function |
| --- | --- |
| game/data | [digest.lsrk:5 `gd_keyed`](../game/data/digest.lsrk#L5), [digest.lsrk:10 `gd_sip_round`](../game/data/digest.lsrk#L10), [digest.lsrk:81 `gd_hash_raw`](../game/data/digest.lsrk#L81), [digest.lsrk:118 `gd_finish`](../game/data/digest.lsrk#L118), [digest.lsrk:135 `gd_digest`](../game/data/digest.lsrk#L135), [digest.lsrk:148 `gd_hash_bytes`](../game/data/digest.lsrk#L148), [digest.lsrk:155 `gd_hash_str`](../game/data/digest.lsrk#L155) |

<a id="family-32"></a>
## Spatial key hash (1)

| Crate | File, line and function |
| --- | --- |
| game/spatial | [shape.lsrk:444 `game_space_home`](../game/spatial/shape.lsrk#L444) |

## Survey coverage

All 73 crate directories are included. Counts exclude the test and vendor paths above. Zero means no matching local helper was identified in this survey.

| Crate | Functions examined | Families |
| --- | ---: | ---: |
| canvas | 51 | 5 |
| cli/governs | 7 | 1 |
| cli/op | 0 | 0 |
| color | 149 | 2 |
| contract/certify-validator | 33 | 10 |
| contract/syntax | 75 | 3 |
| data/actor-api | 1 | 0 |
| data/crypto | 12 | 2 |
| delivery | 18 | 4 |
| diag | 94 | 11 |
| engine/api | 46 | 1 |
| engine/core | 72 | 0 |
| engine/core-eval | 105 | 13 |
| engine/slice | 1 | 0 |
| engine/stdlib | 19 | 2 |
| engine/style/api | 17 | 2 |
| engine/wire | 33 | 1 |
| explore | 4 | 0 |
| filesystem | 97 | 12 |
| fs | 27 | 0 |
| game/core | 32 | 2 |
| game/data | 123 | 9 |
| game/durable | 26 | 4 |
| game/host | 49 | 2 |
| game/input | 131 | 6 |
| game/math | 158 | 3 |
| game/music | 69 | 0 |
| game/spatial | 88 | 2 |
| game/store | 1 | 0 |
| gpu/device | 109 | 7 |
| gpu/manifest | 77 | 9 |
| gpu/painter | 38 | 0 |
| grants | 142 | 11 |
| js/admit | 73 | 5 |
| js/value | 112 | 16 |
| kernel/schema | 134 | 10 |
| layout/api | 41 | 0 |
| layout/shapes | 61 | 1 |
| layout/unit | 115 | 9 |
| location | 203 | 10 |
| markdown | 183 | 12 |
| model | 121 | 9 |
| modules/builtins-parity | 8 | 0 |
| modules/documents-parity | 1 | 0 |
| modules/subtle-crypto | 1 | 0 |
| motion | 0 | 0 |
| num | 62 | 6 |
| painted | 0 | 0 |
| piece-table | 69 | 9 |
| plan | 45 | 3 |
| route | 143 | 12 |
| scene | 62 | 9 |
| sdui/wire | 106 | 5 |
| secrets | 1 | 0 |
| session/host | 0 | 0 |
| session/verify/api | 54 | 10 |
| store/api | 23 | 5 |
| store/collection-api | 206 | 8 |
| store/conformance | 1 | 1 |
| store/faults | 30 | 4 |
| store/files | 15 | 1 |
| store/memory | 33 | 1 |
| store/operation | 68 | 8 |
| store/reader | 33 | 6 |
| store/sqlite | 3 | 0 |
| store/web | 3 | 1 |
| svg-parse | 108 | 4 |
| text/balance | 9 | 0 |
| text/tables | 48 | 4 |
| text/typeset | 38 | 3 |
| toolchain/api | 110 | 12 |
| trust | 75 | 5 |
| vector | 22 | 1 |

# Apple tool origin group

This is the interface and ownership plan for the nine paths in the origin row of
[GROUPS.tsv](../GROUPS.tsv). See [coverage.csv](coverage.csv) for implementation
status. The lead owns the shared layouts in [types.lsrk](../types.lsrk).

| Rust item in build | K interface | Owned state and lifetime |
|---|---|---|
| account_origin::selected, select, select_in | at_selected, at_origin_select_in | The selection job holds the compile and manifest replies until it publishes a record, absence or the first refusal. |
| account_origin::record, unsupported | at_origin_record, at_origin_unsupported | K reads borrowed auth fields, scopes, grants and plan predicates in order. The caller adopts only successful output bytes. |
| account_origin::C_HEADER, DELIVERY_HOOKS, START, hooks, startup | at_origin_assets, at_origin_startup | K holds static text and builds the filtered registry, declarations and ordered source list. The build owns final buffers. |
| account_origin::archive, link, entitle, transport | at_origin_product_archive, at_origin_auth_link, at_origin_entitle, at_origin_transport | The link job holds arguments, sign-in choice and XML through host writes and derq completion. |
| origin::Target, Origin | AtOriginTarget, AtOrigin | The source owner lends standalone directory and compile-only state. The build retains envelope, range, collection and optional sign-in record through linking. |
| origin::compile, compile_in, compile_for_build, compile_for_build_in | at_origin_compile | Contract owns session, plan, map and compiler errors. K orders provider calls and target validation before dispatch. |
| origin::admit_ios_collection, Origin::select, window_refusal, view_prefix | at_admit_ios_collection, at_origin_select, at_origin_message, at_origin_view_prefix | K chooses the first failure or publishes the selected handles. Selection lends drawer and checked envelope results. |
| origin::collection_declaration_range | at_origin_range | K derives UTF-8 byte bounds while the map lends source text. |
| origin_product::Probe, build, build_probe | AtProbe, at_origin_build | The qualification job validates options and borrows probe name and source through the product request. |
| origin_product::build_target_origin_archive, build_target_origin_archive_with_options | at_build_target_origin_archive | K orders recipe, command, artifact and registry requests. Catalogue and core lend command and archive results. |
| origin_product::product_archive, archive, command | at_origin_product_archive, at_origin_command, at_origin_directory | K selects the unit, output path and ordered arguments. The host releases process resources after completion. |
| origin_product::RESOURCE, START, link, identifiers, startup | at_origin_assets, at_origin_link, at_origin_startup | K chooses entries and resource path. Build owns the envelope until write completion and adopts emitted text and paths. |

Use the sourced lane environment and run `./check.sh` from this directory.
`./check.sh build` needs no Rust checkout. The primary benchmark will compare
optimized Rust and K transport selection over all Boolean inputs. Alternate
the order, verify the output, record raw pairs, a same-code control and storage.
A noisy tie cannot qualify a replacement. Shipping Rust stays in place.

Transport checkpoint scaffolding has 17 Rust harness lines, 37 Rust benchmark
lines and 107 Python driver lines. No adapter yet.

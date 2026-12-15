`# Collection lowering
`
`This group owns the seven rows in [coverage.csv](coverage.csv). The table
`is the interface plan. Coverage records which parts have executable evidence.
`
`| Rust interface | K counterpart | State and lifetime |
`|---|---|---|
`| collection::check_collection_port | cl_check_collection_port | Borrow the first two declarations, return the first refusal with a complete diagnostic. |
`| collection::check_reveal, row_list | cl_check_reveal, cl_row_list | Borrow view and literal projections during the call. K tracks row ancestry and matches targets. |
`| Lowerer::bind_keep_mounted, check_collection | cl_bind_keep_mounted, cl_check_collection | Borrow types, attributes, expanded children and style resolutions. K selects the property, flow constraint and earliest failing span. |
`| origin::FinalizeAccount | ClRequest op 7 and ClCompletion | Entry lends the mutable candidate to the finalizer once. K owns request identity, cancellation and publication. |
`| origin::Origin, state, finalize_account | ClCollectionOrigin.state, .finalize_account | One job owns the descriptor and optional pending operation until return. |
`| Origin::new, OriginState::new | cl_origin_new | K selects a single declaration. The input generation retains syntax and spans. |
`| OriginState | ClOriginState | K owns reads, writes, status allocation, outcomes by authored span, entities, draft shapes, sites and window. Entry releases private storage on rejection. |
`| OriginState::serves, set_paging, set_action | cl_origin_serves, cl_origin_set_paging, cl_origin_set_action | Selected descriptor owns the source and current paging and action IDs. |
`| OriginState::has_write, list_pitch, set_region | cl_origin_has_write, cl_origin_list_pitch, cl_origin_set_region | Span tables belong to the generation. The descriptor keeps the last matching estimate and region. |
`| Lowerer::declare_origin | cl_declare_origin | K walks actions, bounds each path, allocates outcomes once per named write and prepares schema and status rows. |
`| Lowerer::origin_subject, origin_status, origin_write | cl_origin_subject, cl_origin_status, cl_origin_write | K orders arguments, slots, marker bytes, local saves, loads and releases. The expression builder owns nested code and the plan owns completed rows. |
`| Origin::encode, OriginState::encode | cl_origin_encode | K selects authority, order, served mapping, partition and frame. On success the caller owns the admitted plan and bytes together. |
`| work::Work and declaration, schema_fields, bounded_sites, argument_fields, status_slots, status_reads, window, sites, encodes | cl_col_work, nine u64 counters in that order | K charges visits through ordinary failure. A trap discards the job and leaves charges unknown. |
`
`Build in the order of [PLAN.md](../PLAN.md). Join foundation and its
`dependencies once before this group's files. Run `./check.sh` with
`RUST_TREE set to the Exact3 checkout and the tool and cache variables
`from PORTING.md. The performance command is `./check.sh bench`. Its
`workload checks the first declaration on a target without a port.
`Compare alternating optimized elapsed samples and peak process RSS on
`the same input. No production performance threshold is inferred.

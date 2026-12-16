# Apple stamp K exports

The release client can vendor **[shared/stamp_loans.lsrk](shared/stamp_loans.lsrk)** unchanged. It has no imports and no Rust dependency. Names, field order, field types, tags and absence conventions below are stable. Copy the file beside the importing K module. Import every record type named by that module, including nested types, directly from this file.

| Rust item | Public K record | Operations in stamp_loans.lsrk |
|---|---|---|
| SdkTarget | AstSdkTarget | ast_stamp_sdk, ast_stamp_label |
| HostPackManifest | AstHostPackManifest | ast_stamp_manifest, ast_stamp_select |
| HostPartPin | AstHostPartPin | ast_stamp_pin, ast_stamp_find_pin |
| StampRequest | AstStampRequest | ast_stamp_request, ast_stamp_options, ast_stamp_request_valid |
| StampError | AstStampError | ast_stamp_error, ast_stamp_error_reason, ast_stamp_error_display |

## Loans

One request borrows an immutable byte pool and associated K row tables. Keep them alive and in order through the last use of any copied record, including signing and progress callbacks. All records are numeric values. A copy retains offsets and row indices. It does not copy the payload. Use one pool for every record passed to a given operation. A producer can append to the pool between calls if old offsets still refer to the same bytes.

AstStampSpan has start and length, both u32. A byte span refers to raw path bytes for paths and to already validated UTF-8 for strings. A row range counts rows. The absent span is (4294967295, 4294967295). Construct it with ast_stamp_none and test it with ast_stamp_absent. Present empty spans have length zero, including at the end of the pool. ast_stamp_fits checks a required range against a byte or row count without adding its endpoints. After it succeeds, use pool.tail(span.start).take(span.length). Optional row indices use 4294967295 for absence. Every index is zero-based. These functions validate the ranges they use. Producers still own validation of the other fields and referenced tables.

## SDK and host pack

* AstSdkTarget.kind is the ast_sdk result, 1 device or 2 simulator. ast_stamp_sdk maps any other tag to 0. ast_stamp_label accepts field 0 for the name, 1 for the part and 2 for the artifact target. It returns the ast_label ID or 4294967295 on invalid input. This preserves the CLI part IDs 2 and 3.
* AstHostPartPin stores part and sha256 byte spans and archive_bytes as u64. Pass a Slice[AstHostPartPin] to ast_stamp_find_pin. It finds the first ios-dev-host or ios-sim-host for the selected SDK. It returns the absolute row index, −1 for absence or −2 for an invalid SDK or a malformed span it needs. Preserve the full archive length. The SHA text is opaque here.
* AstHostPackManifest carries schema_version, commit, target, plan_format_version, plan_format_contract, kernel_schema_digest, sdk and hosts. The two versions are u32. AstPlanFormatContract and AstSdkMetadata are inline. hosts is a range in a Slice[AstHostTemplate]. The contract's optional_table_digests is a range of AstStampTableDigest rows, each with name and digest byte spans. All seven SDK metadata fields are byte spans.
* AstHostTemplate mirrors the thirteen Rust fields in declaration order. host_bytes is u64. surface_set is the provider's u32 surface-set row. required_privacy_apis addresses AstStampPrivacyApi rows whose category is a string span and whose reasons address a table of string spans. core_admission_digest, ledger_path and symbols_id are optional spans.
* ast_stamp_select checks the artifact target, then chooses the first preferred dev-device or dev-sim template, falling back to the first host in the range. It returns an absolute template index, −1 for no host, −2 for a target mismatch or −3 for malformed input. For a mismatch use stamp.target-mismatch. An empty matching pack gives stamp.manifest-invalid. The SDK metadata in a manifest is distinct from the SDK requested by a build.

## Stamp request and errors

ast_stamp_request takes the three path spans in app, host pack, output order, the SDK, host target and environment. Target ordinals follow exact_toolchain_api::Target::ALL, 0 Linux x64, 1 Linux arm64, 2 Mac arm64, 3 Windows x64. Environment bits 0 through 3 are has_xcode, has_android_sdk, has_remote_ios_host and game_module. All options initially have no value and allow_unpinned_host_pack is 0.

Use ast_stamp_options to set or clear expected_commit, allow_unpinned_host_pack, bundle_id_override, version_override, build_number_override and part_pin together. Supply the byte count and number of pin rows. False leaves the request unchanged. ast_stamp_request_valid also checks a directly constructed request. It validates the SDK, target, environment, 0/1 override, paths, optional spans and pin index. Use the resolved stamping pin here. Planning can borrow a different manifest and pin.

AstStampError holds code and message spans. ast_stamp_error_reason uses the CLI release phase. For phase 4 only, stamp.compile-failed selects 8. For phase 6 only, stamp.signing selects 9. Other errors preserve the supplied phase. Invalid spans return 0. Use the message span alone for a message-only diagnostic. ast_stamp_error_display writes code, colon, space and message for Rust Display. It returns −1 for an invalid span or the required byte count. A short destination is untouched.

## Existing release decisions

The CLI's existing declaration join can continue to vendor [lib.lsrk](lib.lsrk) for ast_sdk, ast_label, ast_event and ast_error, [host_manifest.lsrk](host_manifest.lsrk) for ast_host_text and [stamp.lsrk](stamp.lsrk) for ast_step. These are the existing joined functions with their dependencies. Only stamp_loans.lsrk is needed for the independent object interface. ast_event returns flags 0 at start and 7 at completion. ast_step requests signing at step 5 when a signer is present. The host retains the actual signer and event writer.

[The importing client](oracle/loan_client.lsrk) demonstrates cross-file edits, invalid ranges and nonzero table offsets. Run `./check.sh shared` from this directory to check an isolated copy. No CLI source or Exact3 checkout is needed for this focused check. The loans carry already decoded values. Host file reads, typed JSON decoding and the CLI's adoption of the new API remain separate work.

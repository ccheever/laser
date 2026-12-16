python3 -B "$group/oracle/adapter/install.py"
(
  cd work
  export CARGO_ENCODED_RUSTFLAGS=$'-L\x1f'"dependency=$here"$'\x1f--extern\x1f'"inline_ffi=$here/libinline_ffi.rlib"$'\x1f--extern\x1f'"su=$here/libinline_ffi.rlib"
  export CARGO_ENCODED_RUSTDOCFLAGS="$CARGO_ENCODED_RUSTFLAGS" RUST_TEST_THREADS=2
  CS_INLINE_CALLS="$here/invocations" cargo test --offline --locked -p contract-syntax -p contract-validate || exit 1
  cargo test --offline --locked --no-run -p contract-syntax --lib --message-format=json >"$here/test-artifacts" || exit 1
  python3 "$group/oracle/adapter/controls.py" check || exit 1
  test_name=inline::tests::route_screens_and_their_subsections_refuse_visit_owned_pages
  if CS_INLINE_BYPASS_OUTLET=1 cargo test --offline --locked -p contract-syntax --lib "$test_name" -- --exact >"$here/bypass.log" 2>&1; then
    echo "Bypassed outlet was accepted"
    exit 1
  fi
  grep -F "test $test_name ... FAILED" "$here/bypass.log" >/dev/null || exit 1
  reject_skip(){
    if env "$1" cargo test --offline --locked -p contract-syntax --lib "inline::tests::$2" -- --exact >"$here/$3.log" 2>&1; then
      echo "Accepted bypass of $3"
      exit 1
    fi
    grep -F "test inline::tests::$2 ... FAILED" "$here/$3.log" >/dev/null || exit 1
  }
  reject_skip CS_INLINE_SKIP_EXPANSION=1 a_repeated_computed_prop_is_evaluated_once_per_binding expansion
  reject_skip CS_INLINE_SKIP_OWNED=1 gated_device_fact_is_lifted_per_instance_and_hoisted_refreshes_rewrite owned
  reject_skip CS_INLINE_SKIP_BODY=1 a_tab_panel_is_one_arm_in_both_expansions body
  reject_skip CS_INLINE_SKIP_FILL=1 an_inject_read_twice_in_one_binding_is_evaluated_once fill
  reject_skip SU_SKIP=1 substitution_never_captures_a_replacements_free_name subst_expr
  reject_skip SU_SKIP=1 a_renamed_expression_let_preserves_call_heads_and_renames_value_references subst_call
  reject_skip SU_SKIP=7 shared_prop_reads_preserve_substitution_under_branches_and_binders share_props
  reject_skip SU_SKIP=2 a_statement_let_is_renamed_apart_from_a_replacement_for_the_rest_of_its_block subst_stmt
) >integrated.log 2>&1 || { tail -70 integrated.log; exit 1; }
grep -E 'Running |test result:' integrated.log

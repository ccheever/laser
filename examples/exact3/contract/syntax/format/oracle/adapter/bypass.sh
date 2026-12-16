(
 cd work
 export CARGO_ENCODED_RUSTFLAGS=$'-L\x1f'"dependency=$TMPDIR"$'\x1f--extern\x1f'"format_ffi=$TMPDIR/libformat_ffi.rlib"
 for fault in session semantic layout tokens slate origin mark restore; do
   case $fault in
     origin) filter=migration_refusals_locate_the_authored_expressions ;;
     mark|restore) filter=press_migration_refuses_the_conflicting_paint_in_the_authored_file ;;
     *) filter=sessions ;;
   esac
   log="$TMPDIR/bypass-$fault.log"
   if FMT_BYPASS="$fault" cargo test --offline --locked -p contract-syntax --tests "$filter" >"$log" 2>&1; then
     tail -20 "$log"; exit 1
   fi
   grep "test .*$filter .*FAILED" "$log" || { tail -30 "$log"; exit 1; }
 done
) | tee bypass.log

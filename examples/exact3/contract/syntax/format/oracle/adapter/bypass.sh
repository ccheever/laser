(
 cd work
 export CARGO_ENCODED_RUSTFLAGS=$'-L\x1f'"dependency=$TMPDIR"$'\x1f--extern\x1f'"format_ffi=$TMPDIR/libformat_ffi.rlib"
 while read -r fault; do
   case $fault in
     authored_errors) filter=migration_refusals_locate_the_authored_expressions ;;
     mark|restore_errors) filter=press_migration_refuses_the_conflicting_paint_in_the_authored_file ;;
     *) filter=sessions ;;
   esac
   suite=it
   if [[ "$filter" == sessions ]]; then suite=formatter_probe; fi
   log="$TMPDIR/bypass-$fault.log"
   if FMT_BYPASS="$fault" cargo test --offline --locked -p contract-syntax --test "$suite" "$filter" >"$log" 2>&1; then
     tail -20 "$log"; exit 1
   fi
   grep -q "test .*$filter .*FAILED" "$log" || { tail -30 "$log"; exit 1; }
   echo "refused $fault"
 done < "$TMPDIR/entries.txt"
) | tee bypass.log

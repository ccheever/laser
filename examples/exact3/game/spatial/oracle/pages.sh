cat "$dir/spatial.lsrk" oracle/pages.lsrk >"$dir/pages_check.lsrk"
"$LASER" test "$dir/pages_check.lsrk" --target=native64 2>&1 | tee "$dir/pages.log"

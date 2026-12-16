{
  echo '#![allow(dead_code,unused)]'
  echo 'use contract_syntax::{grammar_table,Span,SyntaxError};'
  echo 'include!("private.rs");'
  echo 'mod adapted {'
  cat "$group/oracle/adapter/slate.rs"
  echo '}'
  cat "$group/oracle/bench.rs"
} >bench.rs
rustc --edition=2024 -O -Cpanic=abort bench.rs @stock.args --extern "format_ffi=$TMPDIR/libformat_ffi.rlib" -L "$TMPDIR" -o bench
python3 - <<'PY'
import resource,subprocess
subprocess.run(['./bench'],check=True)
print('combined peak RSS, host ru_maxrss units:',resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)
PY

set -euo pipefail
# Only the scalar decoder and validator are needed from the unchanged snapshot.
sed -n '/^\/\/ Low word is the scalar/,/^\/\/ Case data/{ /^\/\/ Case data/!p; }' vendor/base/002/text.lsrk > "$d/base.lsrk"
cat "$d/base.lsrk" records.lsrk decimal.lsrk writer.lsrk lib.lsrk date.lsrk digits.lsrk text.lsrk utf8.lsrk js.lsrk piece.lsrk > "$d/num.lsrk"
cat "$d/num.lsrk" tests.lsrk text_tests.lsrk js_tests.lsrk piece_tests.lsrk oracle/replay.lsrk > "$d/tests.lsrk"
cat "$d/tests.lsrk" oracle/refusals.lsrk > "$d/direct.lsrk"

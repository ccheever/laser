#!/usr/bin/env bash
set -euo pipefail
# kmutate copies this directory. Read the joined prerequisites once.
if [[ -n ${KMUTATE_ROOT:-} ]]; then
  cat "$TREE_BASE" $(cat sources.txt) tests.lsrk oracle/vectors.lsrk > checks.lsrk
  python3 -B - <<'PY'
import os,re,sys
sys.path.insert(0,"oracle")
import mutations as m
subjects={
 "controls":"controls|test_type|edits_text|is_input|is_scroll|CS_TREE_CONTROLS",
 "merge":"test_merge|test_conflict|test_rebase",
 "collections":"test_forms|test_word|COMPOSITE_KEY",
 "vnext":"test_merge|test_word|match_pattern|outcome_variant|test_target|STYLE_LIST",
 "schema":"test_wire","store":"test_wire","transfer":"test_wire",
 "ast":"span|test_ast|test_message|test_action|test_shape|cs_use_name|test_range|test_names",
 "state":"STATE|PLACEHOLDER|state_|test_attr",
 "spelling":"test_suggestion|one_spelling_edit",
}
pat=subjects[os.environ["TREE_SUBJECT"]]
code="".join(line for line in m.source.splitlines(keepends=True)
             if not line.startswith("  if not (") or re.search(pat,line))
open("trial.lsrk","w").write(m.select(code,".*"))
PY
  "$LASER" test trial.lsrk
  exit
fi
export TREE_BASE="$PWD/syntax.lsrk"
cd "$group_src"
result=0
for file in ${TREE_FILES:-$(cat sources.txt)}; do
  export TREE_SUBJECT="${file%.lsrk}"
  kmutate "$file" --root . --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; bash oracle/mutate.sh' --out "$here/$file.tsv" "$@" || result=1
done
exit "$result"

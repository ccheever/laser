# The root join already includes History. Select its frame decision
# unchanged for standalone builds, without the unrelated queue owners.
prelude=()
while IFS= read -r part; do prelude+=("$part"); done < deps
cat "${prelude[@]/#/../}"
sed -n '/^record GcHistoryFrame:/,/^[[:space:]]*return GcHistoryFrame(/p' ../history/control.lsrk
sed -n '/^pub fn gc_frames_since(/,/^$/p' ../frames/scopes.lsrk

# The root join already includes History. Select its frame decision
# unchanged for standalone builds, without the unrelated queue owners.
mapfile -t prelude < deps
cat "${prelude[@]/#/../}"
sed -n '/^record GcHistoryFrame:/,/^\s*return GcHistoryFrame(/p' ../history/control.lsrk

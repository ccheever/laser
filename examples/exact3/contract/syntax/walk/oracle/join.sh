# The group uses the tree schema and its field lookup, plus the frozen
# declarations. Use the same sources for the independent, smaller replay.
cat "$group/../shared.lsrk" "$group/../tree/schema.lsrk" > base.lsrk
sed -n '/^fn cs_tree_shape(/,/^$/p' "$group/../tree/store.lsrk" >> base.lsrk
cp base.lsrk walk.lsrk
while read -r name; do cat "$group/$name" >> walk.lsrk; done < "$group/sources.txt"

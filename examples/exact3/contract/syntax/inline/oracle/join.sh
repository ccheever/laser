src="$group/.."
sed 's/^pub record /record /' "$src/vendor/base/fields.lsrk" | expand -t 2 >lib.lsrk
sed '1d' "$src/vendor/base/number.lsrk" | expand -t 2 >>lib.lsrk
cat "$src/shared.lsrk" "$src/normalize/store.lsrk" "$src/normalize/objects.lsrk" "$src/normalize/splits.lsrk" >>lib.lsrk
grep -E '^const CS_TREE_(TYPES|VARIANTS|FIELDS):' "${run:-.}/joined.lsrk" >>lib.lsrk
sed -n '1,9p;38,50p;68,115p' "$src/tree/store.lsrk" >>lib.lsrk
sed -n '/^fn cs_walk_len(/,/^$/p' "$src/walk/walk.lsrk" >>lib.lsrk
cat "$src/normalize/document.lsrk" >>lib.lsrk
sed -n '/^pub fn cs_match_pattern_bindings(/,/^$/p' "$src/tree/vnext.lsrk" >>lib.lsrk
sed -n '/^fn cs_norm_copy_node(/,/^$/p' "$src/normalize/view.lsrk" >>lib.lsrk
while read -r name; do cat "$group/$name" >>lib.lsrk; done <"$group/sources.txt"
cat "$group/oracle/identity.lsrk" >>lib.lsrk

cat "$group/../shared.lsrk" "$group/../lex/grammar_table.lsrk" "$group/../tree/schema.lsrk"
sed -n '/^fn cs_tree_shape(/,/^$/p' "$group/../tree/store.lsrk"
cat "$group/../walk/binds.lsrk" "$group/../walk/walk.lsrk"

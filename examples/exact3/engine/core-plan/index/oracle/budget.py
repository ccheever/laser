"""Connect admission to the existing candidate-before-commit paths."""
def budgeted(source):
    def insert(point, addition):
        nonlocal source
        assert source.count(point) == 1, point
        source = source.replace(point, addition + point)

    # The pinned position-map walk and anchor search happen in a
    # different order in K. Count central-row reads separately so they
    # can be charged after the first bulk copy, as in Rust.
    insert('\tvar exhausted=false', '\tlet before_rows=next.entries\n')
    insert('\tif not indexed and msg[0]<', '\tlet central=next.entries-before_rows\n')
    insert('\tif exhausted:\n\t\t// Indexed replacement', '''	if msg[7]!=0:
		let paid=cp_work_replacement(current: msg[7], reads: next.entries, central:, n:, base: next.base, exhausted:)
		if paid!=CP_UNUSED:
			s.entries=paid
			return 9
''')
    insert('\tlet kept_total=s.length-(end-start)', '''	if msg[7]!=0:
		let paid=cp_work_splice(current: msg[7]+s.entries, moved: next.entries-s.entries, start:, tail: s.length-end, n:, base: next.base)
		if paid!=CP_UNUSED:
			s.entries+=paid
			s.front=0
			s.back=0
			return 9
''')
    insert('\tif op==5 or op==6: return cp_index_push(', '''	if op==5 or op==6 or op==9 or op==26:
		let admit=cp_work_admit(edit s:, edit nodes:, edit bytes:, op:, key:, edit msg:)
		if admit!=0: return admit
''')
    return source

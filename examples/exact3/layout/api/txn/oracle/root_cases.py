from pathlib import Path

def root_cases():
    code=[]
    for j,line in enumerate(Path("oracle/roots.txt").read_text().splitlines()):
        n,repeat,full,short,visits,spent,children,charge,k,*items=map(int,line.split())
        assert len(items)==k+full
        code.append(f"""pub fn test_la_txn_roots_{j}() -> bool:
	facets fuel
	var keys: FixedArray[u32, 66]=fixed_new()
	var order: FixedArray[u64, 132]=fixed_new()
	var seen: FixedArray[u8, 66]=fixed_new()
	var receipts: FixedArray[u64, 132]=fixed_new()
	var held: FixedArray[u64, 6]=fixed_new()
	var count: u32=0
	var totals=la_txn_result(LaSpan(start: 0, count: 0))""")
        for i,key in enumerate(items[:k]):
            code.append(f"\tkeys[{i}]={key}")
        code.append(f"""	for i in 0..<{k}:
		let key=keys[i]
		if not la_txn_changed(present: {str(bool(repeat)).lower()}, old_space: 0, space: 0, old_solver: 0, solver: 0): continue
		if seen[key]!=0: continue
		seen[key]=1
		if not la_txn_queue(edit heap: order.as_mut_slice(), count:, depth: 0, index: key, generation: 0): return false
		count=count+1
	while count>0:
		if not la_txn_pop(edit heap: order.as_mut_slice(), count:): return false
		count=count-1
		let key=LaNodeKey(index: as_u32(order[count*2+1]>>32), generation: 0)
		var q=la_layout_job_txn_revalidate_roots(key:, root: true, questions: 1, inside: false)
		let _=la_txn_work(edit counts: totals, spent: 1, children: 0, leaves: 0)
		if not la_txn_answer(edit q:, edit answers: held.as_mut_slice(), edit counts: totals, kind: 0, old: 0, fresh: key.index, hold: key.index, serial: 1, equal: false, has_children: false, refusal: 0): return false
		if not la_txn_diff_done(edit q:, edit counts: totals, edit receipts: receipts.as_mut_slice(), receipt: key.index, emitted: true, consumed: false, patched: false, measured: false): return false""")
        for i,key in enumerate(items[k:]):
            code.append(f"\tif receipts[{i*2}]!={key} or receipts[{i*2+1}]!={key+2**32}: return false")
        code.append(f"\treturn totals.receipts.count=={full} and totals.full_roots=={full} and totals.nodes_revalidated=={visits} and totals.spent=={spent} and totals.child_questions=={children} and totals.short_circuits=={short}")
    return "\n".join(code)+"\n"

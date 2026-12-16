from pathlib import Path

def root_cases():
    code=[]
    for j,line in enumerate(Path("oracle/roots.txt").read_text().splitlines()):
        n,repeat,full,short,visits,spent,children,charge,k,*items=map(int,line.split())
        assert len(items)==k+full
        # The case body takes the directory and journal; see check.turns.
        code.append(f"""pub fn test_la_txn_roots_{j}() -> bool:
	facets fuel
	var a: FixedArray[u64, 3664]=fixed_new()
	var b: FixedArray[u64, 1040]=fixed_new()
	return la_txn_roots_{j}_lent(edit a: a.as_mut_slice(), edit b: b.as_mut_slice())
fn la_txn_roots_{j}_lent(edit a: Slice[u64], edit b: Slice[u64]) -> bool:
	facets fuel
	if a.len<3664 or b.len<1040: return false
	var keys: FixedArray[u64, 264]=fixed_new()
	var receipts: FixedArray[u64, 132]=fixed_new()""")
        for i,key in enumerate(items[:k]):
            code.append(f"\tkeys[{i*4}]={key}")
            if repeat: code.append(f"\tkeys[{i*4+2}]=1")
        code.append(f"""	if not la_txn_fixed_roots(n: {n}, roots: keys.as_slice().take({4*k}), edit receipts: receipts.as_mut_slice(), full: {full}, short: {short}, visits: {visits}, spent: {spent}, children: {children}, charge: {charge}, edit m: a.take_mut(3664), edit log: b.take_mut(1040)): return false""")
        for i,key in enumerate(items[k:]):
            code.append(f"\tif receipts[{i*2}]!={key} or receipts[{i*2+1}]!={key+2**32}: return false")
        code.append("\treturn true")
    return "\n".join(code)+"\n"

from pathlib import Path

def root_cases():
    code=[]
    for j,line in enumerate(Path("oracle/roots.txt").read_text().splitlines()):
        n,repeat,full,short,visits,spent,children,charge,k,*items=map(int,line.split())
        assert len(items)==k+full
        code.append(f"""pub fn test_la_txn_roots_{j}() -> bool:
	facets fuel
	var keys: FixedArray[u64, 264]=fixed_new()
	var receipts: FixedArray[u64, 132]=fixed_new()""")
        for i,key in enumerate(items[:k]):
            code.append(f"\tkeys[{i*4}]={key}")
            if repeat: code.append(f"\tkeys[{i*4+2}]=1")
        code.append(f"""	if not la_txn_fixed_roots(n: {n}, roots: keys.as_slice().take({4*k}), edit receipts: receipts.as_mut_slice(), full: {full}, short: {short}, visits: {visits}, spent: {spent}, children: {children}, charge: {charge}): return false""")
        for i,key in enumerate(items[k:]):
            code.append(f"\tif receipts[{i*2}]!={key} or receipts[{i*2+1}]!={key+2**32}: return false")
        code.append("\treturn true")
    return "\n".join(code)+"\n"

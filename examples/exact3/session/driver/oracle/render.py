from pathlib import Path


def replay():
    tests=[]
    for i,line in enumerate(Path("oracle/layout.tsv").read_text().splitlines()):
        p,n,c,a,b,e,w,r=line.split()
        tests.append(f"""pub fn test_ses_driver_layout_{i}() -> bool:
	return ses_driver_layout(pair: {p}, count: {n}, comparison: {c}, first: f64_from_bits({a}), other: f64_from_bits({b}), expected: f64_from_bits({e}), within: f64_from_bits({w}))=={r}
""")
    return "\n".join(tests)

"""Round trip both sides of each recorded byte tuple through the typed transfer."""
from pathlib import Path

def cases(rows, literal):
    tests=[Path("oracle/wire_tests.lsrk").read_text(),typed(literal)]
    for i,row in enumerate(rows):
        if row[0]=="io":
            a,b=map(literal,row[2:])
            tests.append(f"""pub fn test_at_wire_{i}() -> bool:
\tfacets fuel
\treturn at_diagnostics_roundtrip({a}) and at_diagnostics_roundtrip({b})
""")
    return "\n".join(tests)

def harvest(tree,run,decoder):
    import shutil
    examples=tree/"apple/tool/examples"
    projection=Path("oracle/adapter/wire.rs").read_text().split("    fn encode(")[0]+"}\n"
    (examples/"loan_fields.in").write_text(projection)
    rich=max((v[3] for v in decoder if v[2]),key=len)
    (examples/"diagnostic_valid.json").write_text(rich)
    shutil.copyfile("oracle/loans.rs",examples/"diagnostic_loans.rs")
    return run(["cargo","run","--offline","--locked","-p","exact-apple-tool","--example","diagnostic_loans"],tree)

def typed(literal):
    import json
    tests=[]
    for i,line in enumerate(Path("oracle/loans.jsonl").read_text().splitlines()):
        text,rows,expected=json.loads(line)
        n=len(expected.encode())
        m=len(rows)
        fields="\n".join(f"\trows[{j}]={v}" for j,v in enumerate(rows) if v)
        tests.append(f"""pub fn test_at_record_{i}() -> bool:
\tfacets fuel
\tvar rows: FixedArray[u64,{m}]=fixed_new()
\tvar stack: FixedArray[u32,{3*m//2}]=fixed_new()
\tvar d: FixedArray[u8,{n}]=fixed_new()
{fields}
\tlet n=at_diagnostics_encode(text: {literal(text)}, rows: rows.as_slice(), edit stack: stack.as_mut_slice(), edit d: d.as_mut_slice())
\treturn n=={n} and d.as_slice().eq_at(0,{literal(expected)})
""")
    assert len(tests)==4
    return "\n".join(tests)

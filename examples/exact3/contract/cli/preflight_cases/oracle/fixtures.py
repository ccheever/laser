from check import literal, src, work, run, laser
from lex import join
import json, struct, re, sys
from pathlib import Path

def read_vectors(file):
    return [json.loads(line) for line in file.open()]

def normalize(rows):
    roots={}
    def alias(m):
        key=m[0]
        if key not in roots:
            roots[key]=f"$temp{len(roots)}"
        return roots[key]
    result=[]
    for row in rows:
        text=json.dumps(row,sort_keys=True)
        text=re.sub(r'[^" ]*/exact-preflight-\d+-\d+-\d+',alias,text)
        result.append(json.loads(text))
    return result

def lexical(vectors):
    body=[join(src),(src/"oracle/lexical.lsrk").read_text()]
    names={}
    seen={}
    for v in vectors:
        if 'lex' not in v: continue
        code=v["lex"]
        tag=v["case"].split("::")[0]
        if tag not in ["miswiring","refusal_remedies","regressions"]: tag="entry"
        expected=b"".join(struct.pack("<BHHH",*row) for row in v['tokens'])
        refusal=b''
        if v['refusal']:
            error,line,col,end,message=v['refusal']
            assert error=="syntax-unterminated-string"
            refusal=struct.pack("<BHHH",7,line,col,end)+message.encode()
        if code in seen:
            assert seen[code]==(expected,refusal)
            continue
        seen[code]=(expected,refusal)
        name=f'test_cli_preflight_cases_{tag}_lex_{len(names)}'
        names[name]=v['case']
        body.append(f'pub fn {name}() -> bool:\n  return cli_preflight_cases_lex(src: {literal(code.encode())}, expected: {literal(expected)}, refusal: {literal(refusal)})')
    (work/"lexical.lsrk").write_text('\n'.join(body)+'\n')
    (work/"cases.json").write_text(json.dumps(names,indent=2))
    return len(names)

def test(file,count):
    result=json.loads(run(laser,"test",file+".lsrk","--json",log=file+".json"))
    assert result["ok"] and result["passed"]==count and len(result["entries"])==1
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    assert result["entries"][0]["status"]=="complete"
    print(file,count)
    return count

if __name__=="__main__":
    vectors=normalize(read_vectors(work/'vectors.jsonl'))
    test("lexical",lexical(vectors))

def manifests(vectors):
    base=src/"vendor/base"
    lines=['from "json.lsrk" import base_json',"""
fn cli_preflight_cases_json(plain, expected: Slice[u8]) -> bool:
	facets no_gc, fuel
	var tape: FixedArray[u32,4096]=fixed_new()
	var dst: FixedArray[u8,4096]=fixed_new()
	let n=base_json(s: plain, edit tape: tape.as_mut_slice(), edit dst: dst.as_mut_slice())
	if n!=as_i64(expected.len): return false
	return dst.as_slice().eq_at(0,expected)
"""]
    for f in base.glob("*.lsrk"):
        latest=sorted((src.parents[2]/"base/snapshot").iterdir())[-1]
        assert f.read_bytes()==(latest/f.name).read_bytes()
        (work/f.name).write_bytes(f.read_bytes())
    seen={}
    for row in vectors:
        if not row.get("manifest"): continue
        value=row["manifest"]
        expected=row["canonical"]
        if value in seen:
            assert expected==seen[value]
            continue
        seen[value]=expected
        group="regressions" if row["case"].startswith("regressions::") else "entry"
        lines.append(f'pub fn test_cli_preflight_cases_{group}_json_{len(seen)}() -> bool:\n\treturn cli_preflight_cases_json(plain: {literal(value.encode())},expected: {literal(expected.encode())})')
    (work/"manifests.lsrk").write_text("\n".join(lines)+"\n")
    return len(seen)

def wasm(name,count):
    names=re.findall(r'^pub fn (test_cli_preflight_cases_\w+)\(', (work/(name+".lsrk")).read_text(),re.M)
    assert len(names)==count
    exports=[arg for test in names for arg in ("--wasm-export","laser_"+test)]
    run(laser,"build",name+".lsrk","--lean","--release","--target=wasm32",*exports,
        "-o",name+".wasm",log=name+".wasm.log")
    return int(run("node",src/"oracle/wasm.js",name+".wasm",count))

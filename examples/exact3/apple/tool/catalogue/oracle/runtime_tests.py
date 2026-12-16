"""Probe path joining, helper loans and keyed reads in the pinned catalogue."""
from pathlib import Path
import json,os,shutil,subprocess
from recipe_tests import literal

vectors=Path(__file__).resolve().parent/"runtime_vectors.jsonl"


def examples():
    for paths in [[],[b""],[b"",b""],[b"a"],[b":"],[b"x:y",b""],[b"",b":"],[b"a",b"/b",b""],
                  [b"x",b"x"],[b"a",b"",b"b"],[b"\xff",b"\n"],[b"x\0"],[b"/:",b"~"],[b"  "]]:
        yield "loader",[p.hex() for p in paths]
    for args in [[],["-p"],["-p","s","-p","t"],["",""],["--","--config","y","-p","s"],
                 ["--manifest-path","あ","--config=c","--config","test"],["--config","--"],
                 ["--config",""],["--config","--config","--config="],["--config=é","--config","a b"],
                 ["--config","--config=q","--config"],["--config=","--config","--config",""],
                 ["--config=a=b","--","--config","v"],["--manifest-path","--manifest-path","-p",""]]:
        for name in ["--manifest-path","-p","--config",""]:
            yield "args",[s.encode().hex() for s in [name]+args]
    for op in ("ok","stamp","snapshot","bypass"):
        yield "read",[op]


def harvest(work):
    source=Path(os.environ["RUST_TREE"])/"apple/tool/src/build"
    src=(source/"catalogue.rs").read_text()
    assert 'const LOADER: &str = "DYLD_FALLBACK_LIBRARY_PATH";' in (source/"catalogue_inputs.rs").read_text()
    code=""
    for name in ["fn flag<","fn cargo_options_end(","fn recipe_configs(","fn run_catalogue_command(","fn names("]:
        i=src.index(name)
        code+=src[i:src.index("\n}",i)+2]+"\n"
    i=src.index("    fn read(&self, simulator:")
    code+="impl Catalogue {\n"+src[i:src.index("\n}",i)+2]+"\n"
    (work/"runtime_original.rs").write_text(code)
    shutil.copyfile(Path(__file__).with_name("runtime_reference.rs"),work/"runtime_reference.rs")
    subprocess.run(["rustc","--edition=2021","runtime_reference.rs","-o","runtime_reference"],cwd=work,check=True)
    rows=[]
    for op,values in examples():
        value=subprocess.check_output([work/"runtime_reference",op,*values],cwd=work,text=True)
        rows.append(json.dumps([op,values,value]))
    return "".join(s+"\n" for s in rows)


def cases():
    for index,line in enumerate(vectors.read_text().splitlines()):
        op,fields,answer=json.loads(line)
        code=[f"pub fn test_at_runtime_{index}() -> bool:","\tfacets fuel"]
        if op=="read":
            phase=0
            for action in answer:
                ok=action!="5"
                code.append(f"\tif at_runtime_read(phase: {phase}, bypass: {str(fields[0]=='bypass').lower()}, ok: {str(ok).lower()})!={action}: return false")
                phase=int(action)
        else:
            raw=b""
            cuts=[] if op=="loader" else [0]
            if op=="args":name=bytes.fromhex(fields.pop(0))
            for f in fields:
                raw+=bytes.fromhex(f)
                cuts.append(len(raw))
            code.append(f"\tlet raw={literal(raw)}")
            code.append(f"\tvar cuts: FixedArray[u32,{max(2,len(cuts))}]=fixed_new()")
            for j,v in enumerate(cuts):code.append(f"\tcuts[{j}]={v}")
            code.append(f"\tlet ends=cuts.as_slice().take({len(cuts)})")
            if op=="loader":
                value=bytes.fromhex(answer)
                n=len(value)
                code.append(f"\tvar dst: FixedArray[u8,{n+1}]=fixed_new()")
                call="at_runtime_loader(paths: raw, ends:, edit dst: dst.as_mut_slice()"
                code.append(f"\tif {call}.take_mut({n-1}))!={n}: return false")
                code.append(f"\tif {call})!={n} or not dst.as_slice().eq_at(0,{literal(value)}): return false")
            else:
                flag,*configs=answer.split(" ")
                code.append(f"\tlet pick=at_runtime_flag(args: raw, cuts: ends, name: {literal(name)})")
                if flag=="-":code.append("\tif pick!=4294967295: return false")
                else:
                    v=bytes.fromhex(flag)
                    code.append(f"\tif pick+1>=ends.len or ends[pick+1]-ends[pick]!={len(v)} or not raw.eq_at(ends[pick],{literal(v)}): return false")
                if configs:
                    code.append("\tvar slot: FixedArray[u32,2]=fixed_new()")
                    code.append("\tvar words: FixedArray[u32,24]=fixed_new()")
                    code.append(f"\tif at_catalogue_arguments(args: raw, cuts: ends, edit words: words.as_mut_slice())!={4+len(configs)*2}: return false")
                    for j,c in enumerate(configs):
                        a=4+j*2
                        v=bytes.fromhex(c)
                        code.append(f"\tif not at_runtime_config(cuts: ends, start: words[{a}], end: words[{a+1}], edit slot: slot.as_mut_slice()): return false")
                        code.append(f"\tif slot[0]+1>=ends.len or ends[slot[0]]+slot[1]!=words[{a}] or words[{a+1}]-words[{a}]!={len(v)} or not raw.eq_at(words[{a}],{literal(v)}): return false")
        yield "\n".join(code+["\treturn true\n"])
    yield '''pub fn test_at_runtime_refusal() -> bool:
	facets fuel
	var ends: FixedArray[u32,2]=fixed_new()
	var slot: FixedArray[u32,2]=fixed_new()
	var dst: FixedArray[u8,8]=fixed_new()
	if at_runtime_loader(paths: b"a", ends: ends.as_slice().take(0), edit dst: dst.as_mut_slice())!=0: return false
	if at_runtime_loader(paths: b"a", ends: ends.as_slice(), edit dst: dst.as_mut_slice())!=0: return false
	if at_runtime_flag(args: b"a",cuts: ends.as_slice(),name: b"")!=4294967295: return false
	if at_runtime_read(phase: 3,bypass: false,ok: true)!=0: return false
	ends[0]=1
	if at_runtime_loader(paths: b"a", ends: ends.as_slice(), edit dst: dst.as_mut_slice())!=0: return false
	ends[0]=0
	ends[1]=2
	if at_runtime_loader(paths: b"a", ends: ends.as_slice(), edit dst: dst.as_mut_slice())!=0: return false
	if at_runtime_config(cuts: ends.as_slice(), start: 2, end: 1, edit slot: slot.as_mut_slice()): return false
	if at_runtime_config(cuts: ends.as_slice(), start: 0, end: 1, edit slot: slot.as_mut_slice().take_mut(1)): return false
	return not at_runtime_config(cuts: ends.as_slice(), start: 1, end: 3, edit slot: slot.as_mut_slice())
'''
    yield r'''pub fn test_at_runtime_loader_bounds() -> bool:
	facets fuel
	var ends: FixedArray[u32,3]=fixed_new()
	var dst: FixedArray[u8,6]=fixed_new()
	ends[0]=2
	ends[1]=1
	ends[2]=3
	if at_runtime_loader(paths: b"abc", ends: ends.as_slice(), edit dst: dst.as_mut_slice())!=0: return false
	ends[0]=1
	if at_runtime_loader(paths: b"abc", ends: ends.as_slice(), edit dst: dst.as_mut_slice())!=6: return false
	return dst.as_slice().eq_at(0,b"\x02a::bc")
'''

"""Project the joined program to functions reachable from these cases."""
from pathlib import Path
import re

def reachable(src,cases):
    # Retain the original bodies, including each candidate fault.
    blocks=re.split(r'(?=^(?:pub )?(?:fn |record |sum |const ))',src.replace("@export_abi\n",""),flags=re.M)
    functions={}
    needed=set()
    for block in blocks:
        m=re.match(r"(?:pub )?fn (\w+)\(",block)
        if m: functions[m[1]]=block
        else: needed.add(block)
    pending=[*cases,*needed]
    while pending:
        for name in re.findall(r'\b(web_\w+)\b',pending.pop()):
            if name in functions:
                body=functions.pop(name)
                needed.add(body)
                pending.append(body)
    result="\n".join(b for b in blocks if b in needed)+"\n"+"\n".join(cases)
    code=re.sub(r'^from .*\n','',result,flags=re.M)
    names=set(re.findall(r'\b\w+\b',code))
    imports=[]
    for line in re.findall(r'^from .*',result,re.M):
        module,symbols=line.split(" import ")
        used=[name.strip() for name in symbols.split(",") if name.strip() in names]
        if used: imports.append(module+" import "+", ".join(used))
    return "\n".join(imports)+"\n"+code

def page_cases(rows):
    from replay import strings,boolean
    for block in re.split(r"(?=^pub fn test_web_regions_)",Path("oracle/pages.lsrk").read_text(),flags=re.M):
        yield block
    for i,(kind,*args) in enumerate(rows):
        if kind=="boot":
            press,flags,want=args
            if flags not in (0,8,16,63): continue
            kernel=r'"a\"\u003c--\u003e\u2028"'
            expected=want.replace(kernel,"\x04").replace("capture();","\x01").replace(
                "const rows=['π'];" if press else "const full=[];","\x02").replace("hint();","\x03")
            assert ("\x04" in expected)==(press or not flags&16)
            for hints in (True,False):
                text=expected if hints else expected.replace("\x03","").replace(",regionHints:hints","")
                call=f'web_regions_skeleton(press: {boolean(press)}, hints: {boolean(hints)}, flags: {flags}, DST, edit detail: info.as_mut_slice())'
                # Scratch must accommodate the quoted sentinel before compaction.
                yield strings(f"page_boot_{i}_{int(hints)}",call,text).replace(
                    f"Array[u8,{len(text.encode())}]",f"Array[u8,{len(text.encode())+8}]")

def select(file,cases):
    if file=="stream.lsrk":
        return [c for c in cases if "fn web_regions_page_replay(" in c or "fn test_web_regions_page_" in c]
    if file=="loader_values.lsrk":
        return [c for c in cases if re.search(r'\bweb_regions_(quote_rows|loader_error|alternatives|atom)\(',c)]
    return [c for c in cases if any(" "+n+"(" in c or "="+n+"(" in c or "("+n+"(" in c
            for n in re.findall(r"^(?:pub )?fn (\w+)",Path(file).read_text(),re.M))]

def wasm(source,code,mutant=False):
    import os,subprocess
    names=re.findall(r"^pub fn (test_web_regions_\w+)",code,re.M)
    assert names and len(names)==len(set(names))
    exports=[arg for n in names for arg in ("--wasm-export","laser_"+n)]
    dest=source.with_suffix(".wasm")
    subprocess.run([os.environ["LASER"],"build",source,"--lean","--release","--target=wasm32",
                    *exports,"-o",dest],check=True,stdout=subprocess.PIPE)
    r=subprocess.run(["node","oracle/wasm.mjs",dest],text=True,capture_output=True)
    if mutant:
        failed=re.search(r"Error: laser_(test_web_regions_\w+)",r.stderr)
        if r.returncode==1 and failed and failed[1] in names: return failed[1]
        return None
    if r.returncode: raise RuntimeError(r.stderr[:500])
    assert int(r.stdout)==len(names)
    return len(names)

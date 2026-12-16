"""Build the standalone K graph and fixed test programs, without Rust."""
import os, re, subprocess, sys
from pathlib import Path as P

def join():
    root=P(os.environ.get("CE_ROOT",".."))
    parts=[root/p[3:] if p.startswith("../") else P(p) for p in P("join.list").read_text().splitlines()]
    # The standalone archive can use the full unedited plan module.
    # Only the combined graph needs to avoid the data group's constants.
    parts=[P("vendor/plan/sources.lsrk") if p==P("support/sources.lsrk") else p for p in parts]
    # Follow the lead's services join, using the current state provider.
    publication=subprocess.check_output([sys.executable,"-B","-c",
        "import sys;sys.path.insert(0,'oracle');import publication_link;print(publication_link.source())"],
        cwd=root,text=True)
    bodies=[publication+"\n"+p.read_text() if p==root/"shared/services.lsrk" else p.read_text() for p in parts]
    joined="\n".join(re.sub(r'^from "[^"]*" import .*',"",body,flags=re.M) for body in bodies)+"\n"

    # Match the lead join. Borrowed arena operations remain graph-internal.
    return re.sub(r"^pub fn (?=.*Arena\[)", "fn ",joined,flags=re.M)

def tests(lines=None):
    if lines is None: lines=P("oracle/capture.tsv").read_text().splitlines()
    cases=[]
    for line in lines:
        op,*fields=line.split()
        if op=="dark":
            args=["true" if f=="1" else "false" for f in fields]
            labels=["initial","dark","changed","expected"]
        elif op=="clock":
            args=["true" if fields[0]=="1" else "false",*fields[1:]]
            labels=["opened","bits","expected","end","start"]
        elif op in ("write","reply","field","reload","launch","refresh","grid","list","inspect","log","generation","queue"):
            args=fields
            labels={"inspect":"opened id state present listed","log":"n start turns heads","generation":"old requested expected","queue":"size drained left","grid":"chord acted prev rev opacity white","list":"rev stamp found scrollable","reload":"opened url staged reset carried","launch":"url expected","refresh":"opened expected tickets","write":"opened valid facts verdict invoked","reply":"seal admission saw ok verdict","field":"opened matches expected"}[op].split()
        else: raise ValueError(op)
        assert len(args)==len(labels)
        params=",".join(f"{k}:{v}" for k,v in zip(labels,args))
        cases.append(f"\tif not ce_origin_{op}_case({params}): return false")
    body=P("oracle/replay.lsrk").read_text()+P("oracle/companion_tests.lsrk").read_text()+P("oracle/inspection_tests.lsrk").read_text()
    for i in range(0,len(cases),16):
        body+=f"\n@export_abi\npub fn test_ce_origin_replay_{i}() -> bool:\n"+"\n".join(cases[i:i+16])+"\n\treturn true\n"
    return body

# Keep the tests with a call path to this file, including callbacks passed
# by name. Drop unrelated functions before compiling the fast Wasm probe.
function=re.compile(r"^(?:@export_abi\n)?(?:pub )?fn (\w+)\b[^\n]*\n(?:[ \t].*\n|\n)*",re.M)

def focus(name):
    selected=set(function.findall(P(name).read_text()))
    sources=join()
    functions={m[1]:m[0] for m in function.finditer(sources+tests([]))}
    def references(body):
        return set(re.findall(r"\b\w+\b",body)) & functions.keys()
    def closure(seeds):
        pending=set(seeds)
        seen=set()
        while pending:
            key=pending.pop()
            seen.add(key)
            pending.update(references(functions[key])-seen)
        return seen
    def relevant(key):
        return not selected.isdisjoint(closure([key]))
    lines=[line for line in P("oracle/capture.tsv").read_text().splitlines()
           if relevant("ce_origin_"+line.split()[0]+"_case")]
    program=sources+tests(lines)
    functions.update({m[1]:m[0] for m in function.finditer(program)})
    roots={key for key in functions if key.startswith("test_ce_") and relevant(key)}
    assert roots,name
    keep=closure(roots)|closure(selected)
    return function.sub(lambda m:m[0] if m[1] in keep else "",program)

def wasm(program):
    folder=P(os.environ["TMPDIR"])
    src=folder/"fault.lsrk"
    output=folder/"fault.wasm"
    src.write_text(program)
    subprocess.run([os.environ["LASER"],"build",src,"--lean","--target=wasm32","--release","-o",output],check=True)
    js=P(os.environ.get("CE_ROOT",".."))/"oracle/wasm_test.js"
    count=int(subprocess.check_output(["node",js,output],text=True,timeout=15))
    assert count==len(re.findall(r"^pub fn test_ce_",program,re.M))>0
    if "pub fn ce_origin_preorder(" in program:
        subprocess.run(["node","oracle/empty_reader.js",output],check=True,timeout=15)
    print(count,"Wasm tests passed",flush=True)

if __name__=="__main__":
    wasm(focus(sys.argv[1]) if len(sys.argv)>1 else join()+tests())

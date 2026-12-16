"""Check the actual production overlay before compiling the joined crate.

A result comparison alone cannot distinguish an identical stock result.
Check each exchanged method for its expected K calls as a separate gate.
"""
from pathlib import Path
import re

def bodies(text):
    # Both sources use a closing brace at the method's own indentation.
    for m in re.finditer(r'^( *)(?:pub(?:\(super\))? )?fn (\w+)\b',text,re.M):
        close=re.search(r'^'+m[1]+r'}$',text[m.start():],re.M)
        if close:
            yield m[2], text[m.start():m.start()+close.end()]

def calls(body):
    return re.findall(r'\b(?:gm_\w+::(gm_\w+)|((?:surface::)?(?:drive|view_config)|Self::reservation))\(',body)

def entries(path):
    result={}
    for name in ('surface','window','host'):
        for method,body in bodies((path/(name+'.rs')).read_text()):
            targets=[a or b for a,b in calls(body.split("{",1)[1])]
            if targets:
                key=name+'.'+method
                assert key not in result,key
                result[key]=(targets,body)
    return result

def check(src,dst,inventory):
    actual=entries(dst)
    wanted={row.split()[0]:row.split()[1:] for row in inventory.read_text().splitlines()}
    assert {k:v[0] for k,v in actual.items()}==wanted
    refused=[]
    helpers=[]
    for key,(targets,body) in actual.items():
        name,method=key.split('.')
        stock=[b for n,b in bodies((src/(name+'.rs')).read_text()) if n==method]
        if key=="surface.read":
            stock=[b for b in stock if "layer:" in b]
        if not stock:
            helpers.append(key)
            continue
        assert len(stock)==1
        # Substitute the exact original method. A method may no longer
        # typecheck against the new struct, so run the call gate first.
        file=(dst/(name+'.rs')).read_text()
        assert file.count(body)==1
        changed=file.replace(body,stock[0])
        assert not any(n==method and [a or b for a,b in calls(b.split("{",1)[1])]==targets
                       for n,b in bodies(changed)),key
        refused.append(key)
    return dict(entries=len(actual),helpers=helpers,stock_substitutions_rejected=sorted(refused))

def inner(body):
    return body.split("{",1)[1].rsplit("}",1)[0]

def contract(dst):
    import hashlib
    return {k:hashlib.sha256(body.encode()).hexdigest() for k,(_,body) in entries(dst).items()}

def validate(dst,inventory):
    # Pin the reviewed consumers as well as their call list. A Rust body
    # computing the same result passes every value comparison, including
    # when K still runs for its side effects.
    expected={row.split()[0]:row.split()[1:] for row in inventory.read_text().splitlines()}
    actual=entries(dst)
    saved=dict(row.split() for row in inventory.with_name("consumers").read_text().splitlines())
    current=contract(dst)
    for key in sorted(expected.keys()|actual.keys()|saved.keys()):
        if key not in actual or actual[key][0]!=expected.get(key) or saved.get(key)!=current[key]:
            raise SystemExit("surface consumer refused "+key)
    return actual

# Preflight on the actual joined crate. Fail before type checking since
# the unmodified methods can refer to Rust fields that no longer exist.
guard="""
    for file in ["surface", "window", "host"] {
        println!("cargo:rerun-if-changed=src/{file}.rs");
    }
    let check = std::path::Path::new(env!("GM_WORK")).join("surface-control/calls.py");
    assert!(std::process::Command::new("python3").arg(check).status().unwrap().success());
"""

def controls(src,tree,group,work,cargo,run):
    import shutil
    dst=tree/"metal/src"
    inventory=group/"oracle/entries"
    actual=validate(dst,inventory)
    control=work/"surface-control"
    control.mkdir(exist_ok=True)
    for f in ["calls.py","entries","consumers"]:
        shutil.copyfile(group/"oracle"/f,control/f)
    build=tree/"metal/build.rs"
    saved=build.read_text()
    assert saved.count("fn main() {")==1
    cmd=cargo(tree,"--lib","--no-run")
    rejected=[]
    helpers={"surface.drive":"surface.layer_change","surface.view_config":"host.attach_view",
             "host.reservation":"host.claim"}
    try:
        build.write_text(saved.replace("fn main() {","fn main() {"+guard))
        run(cmd,"surface-consumers.log")
        for key,(targets,body) in actual.items():
            name,method=helpers.get(key,key).split(".")
            stock=[b for n,b in bodies((src/(name+".rs")).read_text()) if n==method]
            if key=="surface.read":
                stock=[b for b in stock if "layer:" in b]
            assert len(stock)==1,key
            file=dst/(key.split(".")[0]+".rs")
            base=file.read_text()
            # The three extracted helpers have no old method. Use their
            # enclosing stock operation, and account for them separately.
            mutant=body.split("{",1)[0]+"{\n        let _ = (|| {"+inner(body)+"})();\n"+inner(stock[0]).rstrip()+"\n"+re.match(r" *",body)[0]+"}"
            assert base.count(body)==1
            try:
                file.write_text(base.replace(body,mutant))
                assert entries(dst)[key][0]==targets,key
                log=run(cmd,"original-"+key+".log",expected_failure=True)
                assert "surface consumer refused "+key in log,key
                rejected.append(key)
            finally:
                file.write_text(base)
    finally:
        build.write_text(saved)
    return dict(checked=len(actual),helpers=helpers,build_refused=sorted(rejected))

if __name__=="__main__":
    validate(Path("src"),Path(__file__).with_name("entries"))

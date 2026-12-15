"""Link the pinned library with the exact dependencies Cargo selected."""
from pathlib import Path
import json
import os
import subprocess as sp

def libraries(tree):
    cmd=["cargo","build","--offline","--locked","-p","exact-static-web","--message-format=json"]
    data=sp.check_output(cmd,cwd=tree,text=True)
    found={}
    paths=set()
    for line in data.splitlines():
        item=json.loads(line)
        if item["reason"]=="compiler-message":
            print(item["message"]["rendered"])
        if item["reason"]!="compiler-artifact": continue
        for filename in item["filenames"]:
            if filename.endswith((".rlib",".so",".dylib")):
                paths.add(Path(filename).parent)
                found[item["target"]["name"]]=Path(filename)
    args=[]
    for parent in sorted(paths):
        args+=["-L",f"dependency={parent}"]
    for name in ("exact_static_web","base64","sha2","serde_json","oxc_ast","oxc_span","oxc_allocator","oxc_parser","oxc_semantic"):
        args+=["--extern",f"{name}={found[name]}"]
    return args

def compile_rs(d,tree,libs,name,program,extra=()):
    path=d/(name+".rs")
    path.write_text(program)
    sp.run(["rustc","--edition=2021","-O","-Adead_code",path,*libs,*extra,"-o",d/name],check=True)
    return d/name

def header(tree):
    return f'#[path="{tree}/web/src/chunk_policy.rs"] mod policy;\nuse exact_static_web::chunk_api as reference;\n'

def policy_cases(tree):
    # Execute the original test statements with recording entry points.
    import re
    src=(tree/"web/src/chunk_api_tests.rs").read_text()
    bodies=src[src.index("fn a_policy_names_"):src.index("fn chunk_api_fits_")]
    names=re.findall(r"^fn (\w+)\(",bodies,re.M)
    return bodies.replace("#[test]","")+"\nfn harvested(){"+''.join(n+"();" for n in names)+"}\n"

def closure_cases(tree):
    import re
    src=(tree/"web/src/chunk_api_tests.rs").read_text()
    counted=src[src.index("fn counted("):src.index("#[test]",src.index("fn counted("))]
    fixture=counted[counted.index("    let templates"):counted.index("    let mut count")]
    session=re.search(r'close\(&templates, ("[^"]+")',counted)[1]
    return (f'#[path="{tree}/web/src/chunk_closure.rs"] mod closure;\n'+counted+
            f'const FIXTURE_SESSION:&str={session};\nfn fixture_templates()->BTreeMap<String,String>{{\n'+fixture+"templates\n}\n")

def ratchet_cases(tree):
    tests=(tree/"web/src/chunk_api_tests.rs").read_text()
    fn=tests[tests.index("fn seeded_nested_"):tests.index("/// Closes three templates")]
    return fn.replace(fn.split("(")[0],"fn harvested_ratchets")

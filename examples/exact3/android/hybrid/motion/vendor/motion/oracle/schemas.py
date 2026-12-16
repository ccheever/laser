"""Exercise each shared declaration as a sibling import on both targets."""
import json
from test_report import complete, TIMEOUT
import os
from pathlib import Path
import re
import subprocess
import sys


def declarations(source):
    # A nested field's dependency declarations must also be visible.
    matches=re.finditer(r"^(record|sum) (\w+):[^\n]*\n(?:\t[^\n]*\n)+",source,re.M)
    return {m[2]:(m[1],m[0]) for m in matches}


def records(decls):
    return [name for name,(kind,src) in decls.items() if kind=="record"]


def sample(decls,name):
    checks=[]
    def value(ty,field):
        if ty in decls:
            args=[f"{key}: {value(child,field+'.'+key)}"
                  for key,child in re.findall(r"^\t(\w+): (\w+)",decls[ty][1],re.M)]
            assert args,ty
            return ty+"("+", ".join(args)+")"
        i=len(checks)+1
        scalar="true" if ty=="bool" else str(i)+".5" if ty=="f64" else str(i)
        checks.append(f"{field}=={scalar}")
        return scalar
    return value(name,"v")," and ".join(checks)


def run(out):
    out.mkdir(exist_ok=True,parents=True)
    source=Path("types.lsrk").read_text()
    decls=declarations(source)
    assert len(decls)==len(re.findall(r"^(record|sum) ",source,re.M))
    qualified=records(decls)
    schemas=out/"schema.lsrk"
    provider=out/"provider.lsrk"
    app=out/"app.lsrk"
    def invoke(*args):
        p=subprocess.run([os.environ["LASER"],*args],cwd=out,stdout=subprocess.PIPE,
                         stderr=subprocess.STDOUT,text=True)
        try:
            result=json.loads(p.stdout)
        except ValueError:
            raise RuntimeError((args,p.stdout[:1200]))
        assert bool(result["ok"])==(p.returncode==0),(args,result)
        return result
    results={}
    targets=("native64","wasm32")
    for name,(kind,code) in decls.items():
        related=set()
        def visit(key):
            for child in re.findall(r"^\t\w+: (Motion\w+)",decls[key][1],re.M):
                if child not in related:
                    related.add(child)
                    visit(child)
        visit(name)
        schemas.write_text("".join("pub "+decls[k][1]+"\n" for k in decls if k in related)+"pub "+code)
        names=", ".join(k for k in decls if k in related or k==name)
        provider.write_text(f'from "schema.lsrk" import {names}\n\n'
                            f'pub fn relay(x: {name}) -> {name}:\n\treturn x\n')
        app.write_text(f'from "schema.lsrk" import {names}\nfrom "provider.lsrk" import relay\n\n'
                       f'pub fn consume(x: {name}) -> {name}:\n\treturn relay(x)\n')
        if kind=="sum":
            app.write_text(f'from "schema.lsrk" import {names}\n'
                           'pub fn main() -> u32:\n\treturn 0\n')
        result={}
        for target in targets:
            j=invoke("check","app.lsrk","--target="+target,"--json")
            if j["ok"]:
                assert j["modules"]==3
                result[target]="pass"
            else:
                diag=j["diagnostics"][0]["message"]
                if "public record fields require a fixed-width integer" in diag:
                    result[target]="field"
                elif kind=="sum" and "cannot be imported" in diag:
                    result[target]="sum"
                else:
                    raise RuntimeError((name,target,diag))
        assert len(set(result.values()))==1,(name,result)
        results[name]=result["native64"]
    actual=[name for name,outcome in results.items() if outcome=="pass"]
    assert set(actual)==set(qualified),set(actual)^set(qualified)
    schemas.write_text("\n".join("pub "+decls[n][1] for n in actual))
    head='from "schema.lsrk" import '+", ".join(actual)+"\n"
    exports=["relay_"+str(i) for i in range(len(actual))]
    provider.write_text(head+"\n".join(f"pub fn {fn}(x: {name}) -> {name}:\n\treturn x\n"
                                     for name,fn in zip(actual,exports)))
    checks=[]
    for name,fn in zip(actual,exports):
        example,expect=sample(decls,name)
        checks.append(f"@export_abi\npub fn test_motion_{fn}() -> bool:\n"
                      f"\tlet v={fn}({example})\n\treturn {expect}\n")
    app.write_text(head+'from "provider.lsrk" import '+", ".join(exports)+"\n\n"+"\n".join(checks))
    test=complete(invoke("test","app.lsrk",*TIMEOUT,"--json"),"app.lsrk")
    assert test["ok"] and test["passed"]==len(actual),test
    builds={}
    for target in targets:
        b=invoke("verify","app.lsrk","--target="+target,"--lean","--json")
        assert b["ok"] and b["lean_certify_ok"],b
        builds[target]=dict(approved=b['lean_approved_sites'],total=b['lean_total_sites'])
    return dict(commands=["$LASER check app.lsrk --target="+t+" --json" for t in targets]+
                ["$LASER test app.lsrk --native-timeout-ms 3600000 --json"]+
                ["$LASER verify app.lsrk --target="+t+" --lean --json" for t in targets],
                checks=len(results)*len(targets),records=len(decls)-list(results.values()).count("sum"),
                qualified=actual,refused_fields=list(results.values()).count("field"),
                refused_sums=list(results.values()).count("sum"),arms=test['arms'],
                roundtrips=test['passed'],verified=builds)


if __name__=="__main__":
    print(json.dumps(run(Path(sys.argv[1]))))


def separate(body, directory):
    """Move eligible declarations to a sibling without editing their fields."""
    decls=declarations(Path("types.lsrk").read_text())
    names=records(decls)
    schema="\n".join("pub "+decls[k][1] for k in names)
    for name in names:
        declaration=decls[name][1]
        assert body.count(declaration)==1,name
        body=body.replace(declaration,"",1)
    identifiers=set(re.findall(r"\bMotion\w+\b",body))
    for name in names[::-1]:
        if name in identifiers:
            identifiers.update(re.findall(r"^\t\w+: (Motion\w+)",decls[name][1],re.M))
    used=[n for n in names if n in identifiers]
    (directory/"schema.lsrk").write_text(schema)
    header='from "schema.lsrk" import '+", ".join(used)+"\n"
    for path in siblings():
        code=path.read_text()
        assert body.count(code)==1,path
        body=body.replace(code,"",1)
        (directory/path.name).write_text(code)
        names=re.findall(r"^pub (?:record|fn) (\w+)",code,re.M)
        header+=f'from "{path.name}" import '+", ".join(names)+"\n"
    return header+body,used


def siblings():
    return [Path(p) for p in Path("join").read_text().splitlines() if p.startswith("shared/")]


def storage_tests(entry):
    from isolated import suite
    tests=[]
    for path in siblings():
        if suite((path.stem,None))==entry:
            test=path.with_name("test_"+path.name).read_text()
            assert test.startswith(f'from "{path.name}" import ')
            tests.append(test.split("\n",1)[1])
    return "".join(tests)

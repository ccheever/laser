"""Exercise each shared declaration as a sibling import on both targets."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys


def declarations(source):
    # A nested field's dependency declarations must also be visible.
    matches=re.finditer(r"^(record|sum) (\w+):[^\n]*\n(?:\t[^\n]*\n)+",source,re.M)
    return {m[2]:(m[1],m[0]) for m in matches}


def integer_schema(decls):
    return [name for name,(kind,src) in decls.items() if kind=="record"
            and set(re.findall(r"^\t\w+: (\w+)",src,re.M)) <= {"u8","u32","u64","i32","i64"}]


def run(out):
    out.mkdir(exist_ok=True,parents=True)
    source=Path("types.lsrk").read_text()
    decls=declarations(source)
    assert len(decls)==len(re.findall(r"^(record|sum) ",source,re.M))
    qualified=integer_schema(decls)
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
        schemas.write_text("".join(decls[k][1]+"\n" for k in decls if k in related)+"pub "+code)
        provider.write_text(f'from "schema.lsrk" import {name}\n\n'
                            f'pub fn relay(x: {name}) -> {name}:\n\treturn x\n')
        app.write_text(f'from "schema.lsrk" import {name}\nfrom "provider.lsrk" import relay\n\n'
                       f'pub fn consume(x: {name}) -> {name}:\n\treturn relay(x)\n')
        if kind=="sum":
            app.write_text(f'from "schema.lsrk" import {name}\n'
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
        fields=re.findall(r"^\t(\w+):",decls[name][1],re.M)
        args=", ".join(f"{key}: {i}" for i,key in enumerate(fields,1))
        expect=" and ".join(f"v.{key}=={i}" for i,key in enumerate(fields,1))
        checks.append(f"@export_abi\npub fn test_motion_{fn}() -> bool:\n"
                      f"\tlet v={fn}({name}({args}))\n\treturn {expect}\n")
    app.write_text(head+'from "provider.lsrk" import '+", ".join(exports)+"\n\n"+"\n".join(checks))
    test=invoke("test","app.lsrk","--json")
    assert test["ok"] and test["passed"]==len(actual),test
    builds={}
    for target in targets:
        b=invoke("verify","app.lsrk","--target="+target,"--lean","--json")
        assert b["ok"] and b["lean_certify_ok"],b
        builds[target]=dict(approved=b['lean_approved_sites'],total=b['lean_total_sites'])
    return dict(commands=["$LASER check app.lsrk --target="+t+" --json" for t in targets]+
                ["$LASER test app.lsrk --json"]+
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
    names=integer_schema(decls)
    schema="\n".join("pub "+decls[k][1] for k in names)
    for name in names:
        declaration=decls[name][1]
        assert body.count(declaration)==1,name
        body=body.replace(declaration,"",1)
    identifiers=set(re.findall(r"\bMotion\w+\b",body))
    used=[n for n in names if n in identifiers]
    (directory/"schema.lsrk").write_text(schema)
    return 'from "schema.lsrk" import '+", ".join(used)+"\n"+body,used

"""Measure schema eligibility on actual record bodies in types.lsrk."""
from pathlib import Path
import json, os, re, subprocess, sys

types=(Path(__file__).resolve().parents[1]/"types.lsrk").read_text()
records=dict(re.findall(r"^record (\w+):\n((?:\t[^\n]*\n)+)",types,re.M))
assert len(records)==types.count("\nrecord ")
laser=os.environ["LASER"]
ok=[]
failures={}
def run(*cmd):
    return subprocess.run([laser,*cmd],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=60)
def write(name,s):
    Path(name+".lsrk").write_text(s)
def schema(name):
    return f"pub record {name}:\n"+records[name]
# The import surface at 3214567e takes fixed-width numbers and bool.
flat=[name for name,body in records.items()
      if all(field.split(": ")[1] in {"u8","u32","u64","i32","i64","bool"}
             for field in body.splitlines() if field.strip())]
if len(sys.argv)==3 and sys.argv[1]=="--schema":
    Path(sys.argv[2]).write_text("\n".join(map(schema,flat)))
    sys.exit(0)
for name in records:
    write("fields",schema(name))
    write("unit",f'from "fields.lsrk" import {name}\nfn core_read(x: {name}) -> u32:\n\tfacets no_gc\n\treturn 1\n')
    r=run("check","unit.lsrk")
    if r.returncode==0:
        ok.append(name)
    else:
        # The compiler at 3214567e words the rejection of a record whose
        # fields are not fixed-width numbers as "needs a nonempty Copy
        # layout"; earlier pins said "require a fixed-width integer".
        expected=("public record fields require a fixed-width integer",
                  f"public record {name} needs a nonempty Copy layout with fixed-width numbers")
        if not any(m in r.stdout for m in expected):
            raise RuntimeError(r.stdout)
        failures[name]=r.stdout.split("K line")[-1].strip()
assert set(ok)==set(flat)
print(len(ok),"accepted",len(failures),"rejected")
print(ok)
write("fields","\n".join(map(schema,ok)))
def consumer(tag):
    body='from "fields.lsrk" import '+', '.join(ok)+'\n'
    for name in ok:
        fields=re.findall(r"^\t(\w+): (\w+)",records[name],re.M)
        args=', '.join(f"{key}: {'true' if kind=='bool' else i+1}" for i,(key,kind) in enumerate(fields))
        body+=f"fn core_{tag}_{name}() -> bool:\n\tfacets no_gc\n\tlet v={name}({args})\n\treturn "
        body+=' and '.join(f"v.{key}" if kind=='bool' else f"v.{key}=={i+1}" for i,(key,kind) in enumerate(fields))+"\n"
    body+=f"pub fn core_{tag}() -> bool:\n\tfacets no_gc\n\treturn "
    return body+" and ".join(f"core_{tag}_{name}()" for name in ok)+"\n"
write("one",consumer("one"))
write("two",consumer("two"))
write("pair",'from "one.lsrk" import core_one\nfrom "two.lsrk" import core_two\npub fn test_core_shared() -> bool:\n\tfacets no_gc\n\treturn core_one() and core_two()\n')
out={"accepted":ok,"rejected":failures,"checks":{}}
for args in [["check","pair.lsrk"],["verify","pair.lsrk","--lean"],["test","pair.lsrk"],["build","pair.lsrk","--release","--lean","--emit-abi","pair"]]:
    r=run(*args)
    print(args,r.returncode,r.stdout[:170])
    out["checks"][" ".join(args)]=r.returncode
    Path(args[0]+".log").write_text(r.stdout)
Path("imports.json").write_text(json.dumps(out,indent=2)+"\n")
assert all(rc==0 for rc in out["checks"].values()),out["checks"]

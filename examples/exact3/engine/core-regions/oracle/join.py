"""Build the same K unit for integration and isolated mutation runs."""
from pathlib import Path
import re

def join():
    # Select whole unmodified declarations and their transitive dependencies.
    parts = {}
    for file in sorted(Path("vendor").glob("*/*.lsrk")):
        for part in re.split(r"(?m)(?=^(?:pub )?(?:const|fn|record|sum) )",file.read_text()):
            match = re.match(r"(?:pub )?(?:const|fn|record|sum) (\w+)",part)
            if match:
                assert match[1] not in parts,match[1]
                parts[match[1]] = re.sub(r"(?m)^@export_abi\n?", "", part).rstrip()+"\n"
    main = "\n".join(Path(f).read_text() for f in Path("order").read_text().split())
    found = {}
    def include(body):
        for name in re.findall(r"\b\w+\b",body):
            if name in parts and name not in found:
                found[name] = ""
                include(parts[name])
                found[name] = parts[name]
    include(main)
    return "\n".join(found.values())+"\n"+main+"\n"

def replay(raw):
    return raw+Path("oracle/private.lsrk").read_text()+"\n"+Path("oracle/vectors.lsrk").read_text()

def focused(source, file=None, case=None):
    # Slice at whole declarations only. Include every test reaching a
    # declaration in the target file, even through other modules. Keep
    # a generated Rust case for files tested solely by private probes.
    assert (file is None)!=(case is None)
    decl=r"^(?:pub )?(?:fn|record|sum|const) (\w+)"
    parts={}
    for body in re.split(r"(?m)(?=^(?:pub )?(?:fn|record|sum|const) )",source.replace("@export_abi\n","")):
        m=re.match(decl,body)
        if m:
            assert m[1] not in parts
            parts[m[1]]=body
    deps={name:set(re.findall(r"\b\w+\b",body)) & parts.keys() for name,body in parts.items()}
    if case is not None:
        keep={"test_cr_"+case}
    else:
        assert file in Path("order").read_text().split()
        touched=set(re.findall(decl,Path(file).read_text(),re.M))
        assert touched and touched<=parts.keys()
        while True:
            callers={name for name,uses in deps.items() if uses & touched}
            if callers<=touched: break
            touched.update(callers)
        tests={name for name in touched if name.startswith("test_")}
        assert tests,file
        tests.add("test_cr_gates")
        keep=set(re.findall(decl,Path(file).read_text(),re.M)) | tests
    while True:
        need=set().union(*(deps[name] for name in keep))
        if need<=keep: break
        keep.update(need)
    return "\n".join(body for name,body in parts.items() if name in keep)

if __name__=="__main__":
    import os, subprocess, tempfile, sys
    from verdict import complete, OPTIONS
    with tempfile.TemporaryDirectory() as directory:
        test=Path(directory)/"regions.lsrk"
        source=replay(join())
        if len(sys.argv)>1:
            source=focused(source,sys.argv[1])
        test.write_text(source)
        result=subprocess.run([os.environ["LASER"],"test",test,*OPTIONS],capture_output=True,text=True)
        if result.returncode:
            print(result.stdout,result.stderr)
            raise SystemExit(1)
        verdict=complete(result.stdout,test)
        assert verdict["ok"] and verdict["passed"]==source.count("pub fn test_")>0
        assert set(verdict["arms"])=={"native-o3","native-asan-ubsan","pilot"}

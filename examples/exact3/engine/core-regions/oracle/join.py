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

if __name__=="__main__":
    import os, subprocess, json, tempfile
    with tempfile.TemporaryDirectory() as directory:
        test=Path(directory)/"regions.lsrk"
        source=replay(join())
        test.write_text(source)
        result=subprocess.run([os.environ["LASER"],"test",test,"--json"],capture_output=True,text=True)
        if result.returncode:
            print(result.stdout,result.stderr)
            raise SystemExit(1)
        verdict=json.loads(result.stdout)
        assert verdict["ok"] and verdict["passed"]==source.count("pub fn test_")>0
        assert set(verdict["arms"])=={"native-o3","native-asan-ubsan","pilot"}

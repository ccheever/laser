"""Build the private owner separately from the portable engine ABI."""
import json
import os
from pathlib import Path
import re

def build(run, scratch, source, name, owner, filename):
    private = re.sub(r"^@export_abi\n", "", source, flags=re.M).replace("pub fn ", "fn ")
    unit = scratch / (name+".lsrk")
    unit.write_text(private+"\n"+Path(filename).read_text())
    result = json.loads(run(os.environ["LASER"], "build", unit.name, "--owner", owner,
        "--lean", "--release", "--emit-abi", name, "--static-lib", "lib"+name+".a", "--json"))
    assert result["verification_mode"]=="lean4"
    binding=scratch/name/(name+".rs")
    def witness(m):
        label=name+"_"+m[2]
        return (m[1]+'\n        static SEEN: std::sync::Once = std::sync::Once::new();\n'
            +'        SEEN.call_once(|| { let _ = std::fs::write(concat!(env!("TMPDIR"),"/called/'
            +label+'"), b""); });')
    instrumented,n=re.subn(r'(?ms)(^    pub fn r#(\w+)\([^\n]+\{\n(?:(?!^    \}).)*?^        status\(.*?\)\?;)',witness,binding.read_text())
    assert n>0
    binding.write_text(instrumented)
    run("rustc","--crate-type=rlib","--crate-name",name,"--edition=2021","-O","-L","native=.",
        "-l","static="+name, name+"/"+name+".rs","-o","lib"+name+".rlib")
    info=result["lean_ir"]
    return dict(approved=info["approved"],residual=info["total"]-info["approved"])

"""Run one mutated group against its committed Rust vector suites."""
from pathlib import Path
import gzip
import os
import re
import subprocess as sp
import sys


def cases(vectors, names):
    return "".join("@export_abi" + block for block in vectors.split("@export_abi")[1:]
                   if re.search(r"pub fn test_sw_(\w+)_\d+\(", block)[1] in names)


def subset(program, tests):
    # Same transitive call closure as the crate runner, with all constants and types.
    chunks = re.split(r"(?m)(?=^(?:pub )?fn |^(?:const|record|sum) )",
                      program.replace("@export_abi\n", ""))
    def name(chunk):
        m = re.match(r"(?:pub )?fn (\w+)",chunk)
        return m[1] if m else ""
    bodies = {name(chunk):chunk for chunk in chunks}
    needed = set(re.findall(r"\b(\w+)\(",tests))
    pending = list(needed)
    while pending:
        for callee in re.findall(r"\b(\w+)\(", bodies.get(pending.pop(),"")):
            if callee not in needed:
                needed.add(callee)
                pending.append(callee)
    return "".join(chunk for chunk in chunks if not name(chunk) or name(chunk) in needed)+tests


suites = {
    "crc":"crc wide corrupt meter",
    "eight":"arch meter matrix",
    "heads":"heads limits",
    "slot":"layout heads limits",
    "layout":"layout limits",
    "format":"entry wide header bounds words identity layout",
    "header":"header bounds identity prefix",
    "manifest":"manifest",
    "work":"readwork crcprefix crcparts charge corrupt finish",
}


def main():
    source = sys.argv[1]
    root = Path(os.environ["A_ROOT"])
    joined = Path(os.environ["TMPDIR"])/"prefix.txt"
    program = joined.read_text()+"\n".join(Path(f+".lsrk").read_text() for f in "crc eight format header manifest layout slot heads work".split())
    vectors = gzip.decompress((root/"oracle/vectors.gz").read_bytes()).decode()
    tests = cases(vectors, suites[source].split()+["edges_"+source])
    assert tests
    Path("fault.lsrk").write_text(subset(program,tests))
    sp.run([os.environ["LASER"],"build","fault.lsrk","--dev","--lean","--target=wasm32",
            "--wasm-ld-arg","-zstack-size=1048576","-o","fault.wasm"],check=True)
    sp.run(["node",root/"../oracle/wasm.js","fault.wasm"],check=True)


if __name__ == "__main__":
    main()

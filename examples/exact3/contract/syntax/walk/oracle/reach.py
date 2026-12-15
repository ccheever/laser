"""Check which production functions the native replay executes."""
from pathlib import Path
import re
import subprocess
import sys
import tempfile

group = Path(__file__).resolve().parents[1]
run = Path(sys.argv[1]).resolve()
source = (run / "cases.lsrk").read_text()
production = "".join((group / name).read_text() for name in
                     (group / "sources.txt").read_text().splitlines())
assert source.count(production) == 1
scratch = Path(tempfile.mkdtemp(dir=run, prefix="reach."))


def check(name, code, expected):
    folder = scratch / name
    folder.mkdir()
    (folder / "test.lsrk").write_text(code)
    with (folder / "run.log").open("w") as log:
        proc = subprocess.run(["bash", "-ec", 'source "$1" test.lsrk',
                               "reach", str(group / "oracle/fast.sh")],
                              cwd=folder, stdout=log, stderr=subprocess.STDOUT)
    if not (folder / "trial").exists() or proc.returncode != expected:
        raise RuntimeError(name, folder, proc.returncode, (folder / "run.log").read_text()[-500:])


check("control", source, 0)
# Insert a checked out-of-bounds read after the function's facets.
# The build must still succeed. The replay has to detect the trap.
fault = '  let probe=b"x"\n  let _=probe[probe.len]\n'
for match in re.finditer(r"^(?:pub )?fn (\w+)\(.*\n(?:  facets .*\n)?", production, re.M):
    name = match.group(1)
    pos = source.index(production) + match.end()
    check(name, source[:pos] + fault + source[pos:], 1)
    print("reached", name, flush=True)

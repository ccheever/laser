"""Seed copies of a frozen replay. Never mix assertions from two checkouts."""
from join import joined
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

work=Path(os.environ["TMPDIR"])
if sys.argv[1:] == ["trial"]:
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        path = Path(tmp)/"survey.lsrk"
        path.write_text(joined()+"\n"+Path("assertions.txt").read_text())
        sys.exit(subprocess.call([os.environ["LASER"], "test", str(path)]))

with tempfile.TemporaryDirectory(dir=work) as tmp:
    root=Path(tmp)/"copy"
    shutil.copytree(".",root)
    from check import replay, probes
    import json
    vectors=list(map(json.loads,(root/"oracle/vectors.jsonl").read_text().splitlines()))
    tests=replay(vectors)+"\n"+(root/"oracle/misuse.lsrk").read_text()+probes()
    (root/"assertions.txt").write_text(tests)
    for file in reversed((root/"order").read_text().splitlines()):
        if file.startswith("vendor/") or file=="unicode.lsrk":
            continue
        if len(sys.argv)>1 and file not in sys.argv[1:]:
            continue
        output = work/(file+".tsv")
        command = 'if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutate.py trial'
        status = subprocess.call(["kmutate",file,"--root",".","--run",command,"--out",str(output),
               "--jobs","2","--seed","1","--max","12"],cwd=root)
        if status>1 or not output.is_file(): sys.exit(2)

"""Run kmutate with the precise K inputs of a single replay as its copy root."""
from pathlib import Path
import os
import shutil
import subprocess
import sys
import tempfile
from mutate import joined, source


def sample(name, destination):
    with tempfile.TemporaryDirectory(dir=destination) as temp:
        root = Path(temp)
        marker = "// implementation goes here\n"
        script, expected = joined(name, marker)
        before, after = script.split(marker)
        body = source(name)
        assert joined(name,body) == (before + body + after, expected)
        (root/"before").write_text(before)
        (root/"after").write_text(after)
        (root/(name+".lsrk")).write_text(body)
        (root/"oracle").mkdir()
        for file in ["mutate.py","wasm.js","text_limit.js","name_rows.js","label_rows.js","wire_limit.js"]:
            shutil.copyfile(Path("oracle",file),root/"oracle"/file)
        result = destination/(name+".tsv")
        result.unlink(missing_ok=True)
        cmd = ["kmutate",str(root/(name+".lsrk")), "--root",str(root),
               "--jobs",os.environ.get("IBX_JOBS","2"),"--run",f"python3 oracle/mutate.py {name} staged",
               "--out",str(result)]
        rc = subprocess.run(cmd).returncode
        if rc not in [0,1] or not result.exists() or "\ttimeout\t" in result.read_text():
            raise SystemExit(f"incomplete mutation run for {name}")


if __name__ == "__main__":
    dest = Path(sys.argv[1]).resolve()
    dest.mkdir(exist_ok=True,parents=True)
    for file in sys.argv[2:]:
        sample(Path(file).stem, dest)

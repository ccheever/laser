"""Harvest the stock covered-page test's observed work, excluding timing."""
import os
from pathlib import Path
import re
import struct
import subprocess

root=Path(os.environ["RUST_TREE"])
work=Path(os.environ["TMPDIR"])
name="read::authored_inert_work::covered_page_cost_follows_the_open_sheet"
env=dict(os.environ,CARGO_TARGET_DIR=str(work/"stock-target"),RUST_TEST_THREADS="1")
stock=work/"stock"
stock.mkdir(exist_ok=True)
subprocess.run(["cp","-a",str(root)+"/.",stock],check=True)
raw=subprocess.run(["cargo","test","--locked","--offline","-p","exact-scene","--lib",name,"--","--exact","--nocapture"],
    cwd=stock,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
(work/"visit-stock.log").write_text(raw.stdout)
raw.check_returncode()
assert "1 passed; 0 failed" in raw.stdout
source=(root/"scene/src/authored_inert_work.rs").read_text()
target=int(re.search(r"Some\((\d+)\)",source)[1])
visits=re.findall(r"(\d+) rows, bypass coverage (false|true): hit (\d+) [^,]*, preorder (\d+)",raw.stdout)
assert len(visits)==4,visits
with (work/"visits.bin").open("wb") as file:
    for count,bypass,hit,preorder in visits:
        file.write(struct.pack("<5I",int(count),bypass=="true",int(hit),int(preorder),target))
print(visits)

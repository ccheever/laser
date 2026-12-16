"""Unmodified non-ignored tests. Stock output goes in a private workspace."""
import csv
from pathlib import Path
import sys
import json
import os
import subprocess

here=Path(__file__).resolve().parent
group=here.parent
root=group.parent
sys.path.insert(0,str(root/"forms/oracle"))
from fixture import setup,tree,work


def main():
    env=setup()
    for row in csv.DictReader((group/"coverage.csv").open()):
        file=row["rust_path"]
        assert (tree/file).read_bytes()==(Path(env["RUST_TREE"])/file).read_bytes()
    args=["cargo","test","--offline","--locked","--jobs","1","-p","exact-apple-tool","--no-fail-fast",
          "--test","navigation","--test","navigation_phase","--test","tab_observation","--","--test-threads=1"]
    log=work/"navigation-stock.log"
    with log.open("w") as stream:
        status=subprocess.call(args,env=env,cwd=tree,stdout=stream,stderr=subprocess.STDOUT)
    results=[line for line in log.read_text().splitlines() if line.startswith("test result:")]
    print(status,results,flush=True)
    (work/"navigation-stock.json").write_text(json.dumps(dict(command=" ".join(args),exit=status,results=results),indent=2)+"\n")
    assert status==0 and len(results)==3


if __name__=="__main__":main()

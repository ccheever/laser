"""Run the focused audit without a Rust build, or check regenerated data."""
import argparse
import gzip
import os
from pathlib import Path
import subprocess
import sys
import tempfile

root=Path(__file__).resolve().parents[1]
vectors=root/"oracle/vectors"
fixtures={
    "lex":["query_data.lsrk","replay_data.lsrk","type_data.lsrk"],
    "cursor":["keywords.lsrk","repairs.lsrk","closing.lsrk","trees.lsrk"],
}

def unpack(name):
    return gzip.decompress((vectors/(name+".gz")).read_bytes())

def replay(group,work):
    selections=["lex"] if group=="lex" else ["lex","cursor"]
    subprocess.run([sys.executable,"-B",root/"oracle/join.py",work,*selections],check=True)
    if group=="lex":
        suffix=[
            root/"oracle/base_tests.lsrk",root/"lex/tests.lsrk",unpack("query_data.lsrk"),
            root/"oracle/replay.lsrk",unpack("replay_data.lsrk"),
            root/"oracle/type_replay.lsrk",unpack("type_data.lsrk"),
        ]
    else:
        lib=root/"cursor/oracle"
        suffix=[
            unpack("keywords.lsrk"),root/"cursor/tests.lsrk",lib/"control_replay.lsrk",lib/"declaration_replay.lsrk",lib/"args_replay.lsrk",
            lib/"repair_replay.lsrk",unpack("repairs.lsrk"),unpack("closing.lsrk"),lib/"replay.lsrk",unpack("trees.lsrk"),
        ]
    full=[work/"joined.lsrk",*suffix]
    (work/"audit.lsrk").write_bytes(b"".join(x.read_bytes() if isinstance(x,Path) else x for x in full))
    subprocess.run([os.environ["LASER"],"test","audit.lsrk"],cwd=work,check=True)

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("group",choices=list(fixtures))
    parser.add_argument("--compare",action="store_true")
    args=parser.parse_args()
    if args.compare:
        for name in fixtures[args.group]:
            if Path(name).read_bytes()!=unpack(name):
                raise SystemExit(f"regenerated {name} differs from committed oracle data")
        return
    parent=Path(os.environ["CARGO_TARGET_DIR"])/"contract-syntax"
    parent.mkdir(parents=True,exist_ok=True)
    with tempfile.TemporaryDirectory(dir=parent) as work:
        replay(args.group,Path(work))

if __name__=="__main__":
    main()

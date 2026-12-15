"""Run focused kmutate jobs against the same committed Rust answers."""
from pathlib import Path
import os, re, shutil, subprocess, sys
dest=Path(os.environ["TMPDIR"])/"mutations"
dest.mkdir(parents=True,exist_ok=True)
vectors=Path("oracle/vectors.txt").read_text()
for name in sys.argv[1:] or ("ring","wake"):
    file=Path("reload")/(name+".lsrk")
    root=dest/name
    root.mkdir(exist_ok=True)
    shutil.copyfile(file,root/file.name)
    (root/"prior.txt").write_text(Path("types.lsrk").read_text())
    suite=Path("oracle",file.name).read_text()
    suite+="".join(case for case in re.split("(?=pub fn test_)",vectors)
                   if case.startswith("pub fn test_tui_"+name))
    (root/"expected.txt").write_text(suite)
    cmd='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
    cmd+=f'cat prior.txt {file.name} expected.txt > cases.lsrk && "$LASER" test cases.lsrk'
    subprocess.run(["kmutate",file.name,"--root",".","--run",cmd,"--out",dest/(name+".tsv")],
                   cwd=root,check=False)

"""Small three-arm replay of the host projection, including the File path."""
from pathlib import Path
import os
import runpy
import shutil
import subprocess
import sys
import tempfile

src=Path(__file__).resolve().parents[1]
def replay():
    for name in ("document.lsrk","document_tests.lsrk"):
        shutil.copyfile(src/"shared"/name,name)
    # run_path on a file does not add its directory to the import path.
    sys.path.insert(0, str(src/"shared"))
    try:
        v=runpy.run_path(str(src/"shared/file_vectors.py"))
    finally:
        sys.path.pop(0)
    number,flag,branch,body,attr=(v[key] for key in ("number","boolean","branch","then","attr"))
    # Function body, component action (if and let), then view attribute.
    exp=[number,58,0,7,9,0]
    boolean=[flag,58,3,92,14,0]
    expected=[*exp,branch,51,7,92,14,1,body,*boolean,body,51,0,7,9,0,*exp,
              attr,55,0,92,14,1,flag,*boolean]
    size=len(expected)
    pools=("rows: rows.as_slice(), cells: cells.as_slice(), "
           "ranges: ranges.as_slice().take(2*lease.ranges), kinds: kinds.as_slice().take(lease.ranges), "
           "edges: edges.as_slice().take(lease.edges), text:")
    check=f"""  var projected: FixedArray[u32, {size}]=fixed_new()
  if cs_p_tree_view(root: lease.rows, {pools}, edit dst: projected.as_mut_slice())!=CS_NONE: return 90
  for i in 0..<{size}:
    if cs_p_tree_view(root: lease.root, {pools}, edit dst: projected.as_mut_slice().take_mut(i))!=CS_NONE: return 91
  if cs_p_tree_view(root: lease.root, {pools}, edit dst: projected.as_mut_slice())!={size}: return 92
"""
    for i,word in enumerate(expected):
        check+=f"  if projected[{i}]!={word}: return {100+i}\n"
    target=Path("document_tests.lsrk")
    code=target.read_text()
    anchor="  let summary=cs_file_read("
    assert code.count(anchor)==1
    code=code.replace(anchor,check+anchor)
    entry=(src/"cursor/inspection.lsrk").read_text()
    none=next(line for line in (src/"shared.lsrk").read_text().splitlines() if line.startswith("const CS_NONE:"))
    target.write_text(code+"\n"+none+"\n"+entry)
    subprocess.run([os.environ["LASER"],"test",str(target)],check=True)

if __name__=="__main__":
    parent=Path(os.environ["CARGO_TARGET_DIR"])/"contract-syntax"
    parent.mkdir(parents=True,exist_ok=True)
    with tempfile.TemporaryDirectory(dir=parent) as work:
        os.chdir(work)
        replay()

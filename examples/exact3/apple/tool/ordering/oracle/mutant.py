import os, subprocess,sys
from pathlib import Path
work=Path(os.environ["KMUTATE_ROOT"])/"work"
work.mkdir(exist_ok=True)
source="\n".join(Path(p).read_text() for p in Path("order").read_text().splitlines())
tests="\n".join(Path("oracle/"+p+".lsrk").read_text() for p in ["private","frames","stage_tests","vectors","map_tests"])
(work/"cases.lsrk").write_text(source+"\n"+tests)
sys.exit(subprocess.call([os.environ["LASER"],"test","cases.lsrk","--json","--pilot-fuel","50000000"],cwd=work))

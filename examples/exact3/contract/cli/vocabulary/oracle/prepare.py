from command_replay import order
import stage
from pathlib import Path
import os
def prepare(root,work):
    src=stage.full(root,work,order)
    (work/'tryout.lsrk').write_text(src)
    return src
if __name__=='__main__':prepare(Path.cwd(),Path(os.environ['CARGO_TARGET_DIR'])/'vocabulary')

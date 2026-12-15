from pathlib import Path
import os, shutil

def join(root,work):
    shutil.copy(root/'vendor/base/text.lsrk',work)
    shutil.copy(root/'vendor/paths/root.lsrk',work)
    src = 'from "text.lsrk" import base_validate, base_scalar, base_compare\nfrom "root.lsrk" import cli_parent\n'
    if root!=work:
        shutil.copy(root.parent/'shared.lsrk',work)
        shutil.copy(root/'store.lsrk',work)
    src+='from "shared.lsrk" import CliSpan\nfrom "store.lsrk" import CliProofSite, cli_proof_load, cli_proof_locate\n'
    for name in (root/'sources.txt').read_text().splitlines():
        src += (root/name).read_text()+'\n'
    (work/'proof.lsrk').write_text(src)
    return src

if __name__=='__main__':
    join(Path.cwd(),Path(os.environ['CARGO_TARGET_DIR'])/'proof')

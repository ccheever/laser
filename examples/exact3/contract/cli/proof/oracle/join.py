from pathlib import Path
import os, shutil

def join(root,work):
    shutil.copy(root/'vendor/base/text.lsrk',work)
    shutil.copy(root/'vendor/paths/root.lsrk',work)
    src = 'from "text.lsrk" import base_validate, base_scalar, base_compare\nfrom "root.lsrk" import cli_parent\n'
    if root!=work:
        shutil.copy(root.parent/'shared.lsrk',work)
        shutil.copy(root/'store.lsrk',work)
        for name in ('lean_emitter.lsrk','lean_list.lsrk'):
            shutil.copy(root.parent/'shared'/name,work)
    src+='from "shared.lsrk" import CliSpan\nfrom "store.lsrk" import CliProofSite, cli_proof_load, cli_proof_locate\n'
    # The lead's published Lean emitter and list turn, imported unchanged.
    src+='from "lean_emitter.lsrk" import CliLeanEmitter, cli_lean_begin\n'
    src+='from "lean_list.lsrk" import CliLeanList, cli_list_begin, cli_list_request, cli_list_supply\n'
    for name in (root/'sources.txt').read_text().splitlines():
        src += (root/name).read_text()+'\n'
    (work/'proof.lsrk').write_text(src)
    return src

if __name__=='__main__':
    join(Path.cwd(),Path(os.environ['CARGO_TARGET_DIR'])/'proof')

"""Use the portable artifact for a bounded fault sample per production module."""
import os,sys,subprocess,shlex,csv,json,shutil
from pathlib import Path
from collections import Counter

def trial():
    root=Path(os.environ['VP_ROOT'])
    work=Path(os.environ['VP_MUT'])
    src=work/'changed.lsrk'
    src.write_text('\n'.join(Path(p).read_text() for p in (root/'order').read_text().splitlines()))
    private='\n'.join((root/'oracle'/name).read_text() for name in ['private.lsrk','limits.lsrk','audit_limits.lsrk','seam_tests.lsrk','parts_tests.lsrk','round2_regressions.lsrk']).replace('pub fn test_', '@export_abi\npub fn test_')
    src.write_text(src.read_text()+'\n'+private)
    subprocess.run([os.environ['LASER'],'build',src,'--target=wasm32','--release','--lean','-o',work/'changed.wasm'],check=True)
    subprocess.run(['node','oracle/wasm.mjs',work/'changed.wasm',str(private.count('@export_abi'))],check=True,cwd=root)

if __name__=='__main__' and sys.argv[1:]==['trial']: trial()

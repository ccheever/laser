import os, shutil, sys, subprocess, tempfile
from pathlib import Path
from vectors import replay, extra
import re
def wasm(work,src,tests,run):
    (work/'replay.lsrk').write_text(src+'\n'+tests.replace('pub fn test_','@export_abi\npub fn test_'))
    run(1,os.environ['LASER'],'build','replay.lsrk','--release','--lean','--target=wasm32')
    count=tests.count('pub fn test_')
    print(run(2,'node',Path('oracle/wasm.mjs').resolve(),str(count)))
    return count
if __name__=='__main__':
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as d:
        work=Path(d)
        for p in Path('vendor/base').glob('*.lsrk'): shutil.copy(p,work)
        src='\n'.join(Path(p).read_text() for p in ['imports']+Path('order').read_text().split())
        tests=replay(Path('oracle/vectors.txt').read_text())+extra()
        if len(sys.argv)>1:
            module=sys.argv[1]
            groups=dict(framing='line|retry',command='argv|fold|modes|design|boundary',
                        protocol='route|digest|boundary',admission='admission|svg',
                        journal='journal|commit|tickets|recovery',revisions='stale|known|issued')
            parts=re.split('(?m)(?=^pub fn test_)',tests)
            # Trace helpers follow the final test of the preceding file.
            helper=re.findall(r'(?ms)^fn cli_fs_(?:trace|ad_trace)\(.*?(?=^pub fn test_)',tests)
            tests=''.join(helper)+''.join(part.split('\nfn cli_fs_')[0]+'\n' for part in parts
                                      if re.match(r'pub fn test_cli_fs_('+groups[module]+')',part))
        def run(rung,*cmd):
            return subprocess.check_output(cmd,cwd=d,text=True,timeout=240 if rung==1 else 20)
        wasm(work,src,tests,run)

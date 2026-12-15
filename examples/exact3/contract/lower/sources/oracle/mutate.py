"""Stage the same vector suite once for each fault campaign."""
import os, sys, shutil, tempfile, subprocess
from pathlib import Path
from join import src, body, prefix, parts
work=Path(os.environ['CARGO_TARGET_DIR'])/'sources-check'
for stem in sys.argv[1:] or parts:
    file=stem+'.lsrk'
    with tempfile.TemporaryDirectory(dir=work) as d:
        folder=Path(d)
        code=prefix()+body()
        text=(src/file).read_text()
        assert code.count(text)==1
        (folder/'template').write_text(code.replace(text,'// MUTANT')+(work/'tests.lsrk').read_text())
        shutil.copy(src/file,folder/file)
        shutil.copy(src/'oracle/mutant.py',folder/'mutant.py')
        shutil.copy(src/"oracle/focus.py",folder/"focus.py")
        env=dict(os.environ,CL_FILE=file)
        cmd='python3 -B mutant.py'
        if 'LANE_ROOT' in env:
            cmd='bash -c \'source "$LANE_ROOT/lane-env.sh" && python3 -B mutant.py\''
        subprocess.run(['kmutate',file,'--root','.','--run',cmd,'--max',env.get('CL_FAULTS','3'),
                        '--out',str(work/(stem+'.tsv'))],env=env,cwd=d,check=False)

"""Quick native replay for kmutate. One joined library per fresh copy."""
import os, re, subprocess, sys, tempfile
from pathlib import Path
from vectors import files, join, inks

def run(s):
    os.environ['S']=str(s)
    import limits, replay
    src=join(files+' oracle/replay oracle/limits oracle/private')
    src+=inks(Path('oracle/solid.txt').read_text())
    src+=''.join(limits.replay()+replay.cases())
    tests=re.findall(r'pub fn (test_cp_\w+)\(\)',src)
    assert len(tests)>=347
    src+='\n@export_abi\npub fn cp_suite() -> u32:\n\tfacets no_gc, fuel\n'
    for i,name in enumerate(tests,1):
        src+=f'\tif not {name}(): return {i}\n'
    src+='\treturn 0\n'
    (s/'trial.lsrk').write_text(src)
    build=subprocess.run([os.environ['LASER'],'build','trial.lsrk','--dev','--lean',
        '--emit-abi','abi','--static-lib','libtrial.a'],cwd=s,capture_output=True,text=True)
    if build.returncode:
        sys.exit((build.stdout+build.stderr)[-1500:])
    (s/'main.c').write_text('#include "abi/trial.h"\n#include <stdio.h>\nint main(void){uint32_t index=0, status=laser_cp_suite(&index);printf("%u %u",status,index);return status || index;}\n')
    subprocess.run(['cc','main.c','libtrial.a','-lm','-o','trial'],cwd=s,check=True)
    p=subprocess.run([str(s/'trial')],cwd=s,capture_output=True,text=True,timeout=10)
    if p.returncode:
        status,index=map(int,p.stdout.split())
        sys.exit('trap '+str(status) if status else tests[index-1])
    print(len(tests),'vectors and tests passed')

if __name__=='__main__':
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        run(Path(tmp))

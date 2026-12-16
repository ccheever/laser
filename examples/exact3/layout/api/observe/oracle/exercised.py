"""Count calls in an extra build of the replay. The integration library stays pristine."""
from work import *

def exercised(total):
    probe=OUT/'calls'
    probe.mkdir(exist_ok=True)
    for name in ['pages.lsrk','bookmarks.lsrk']:shutil.copyfile(OUT/name,probe/name)
    path=probe/'calls.lsrk'
    shutil.copyfile(OUT/'wasm.lsrk',path)
    run(LASER,'build',path,'--target=native64','--release','--lean','--emit-abi',probe,
        '--static-lib',probe/'libcalls.a')
    generated=(probe/'calls.c').read_text()
    files={}
    names=[]
    fileset=Path('SOURCES').read_text().split()+['saved.lsrk','oracle/storage/bookmarks.lsrk']
    for src in fileset:
        file=API/src if src.startswith('oracle/storage') else ROOT/src
        functions=re.findall(r'^(?:pub )?fn (la_\w+)\(',file.read_text(),re.M)
        assert functions
        files[src]=len(functions)
        for name in functions:
            pattern=r'^(?:static )?uint32_t laser_'+name+r'\([^\n]*\) \{'
            generated,n=re.subn(pattern,lambda m:m[0]+f'\n    entered[{len(names)}]=1;',generated,flags=re.M)
            assert n==1,name
            names.append(name)
    driver=f"""
#include <stdio.h>
int main(void) {{
    for (unsigned i=0;i<{total};i++) {{
        bool ok=false;
        if (laser_la_obs_replay(i,&ok) || !ok) return 1;
    }}
    for (unsigned i=0;i<{len(names)};i++) if (!entered[i]) printf("%u\\n",i);
    return 0;
}}
"""
    (probe/'instrumented.c').write_text(f'static unsigned char entered[{len(names)}];\n'+generated+driver)
    run(os.getenv('CC','cc'),'-std=c11','-O0','instrumented.c','bookmarks.c','pages.c','-lm','-o','instrumented',cwd=probe)
    missing=[names[int(i)] for i in run(probe/'instrumented').split()]
    print('Unexercised functions',missing,flush=True)
    assert not missing,missing
    return dict(command='python3 oracle/exercised.py',functions=len(names),by_file=files)
if __name__=='__main__':
    os.chdir(ROOT)
    print(exercised(len(re.findall(r'^pub fn test_la_', (OUT/'wasm.lsrk').read_text(),re.M))))

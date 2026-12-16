"""Native check for each kmutate copy. Pass committed cases to the same
K replay functions through the C ABI to avoid compiling hundreds of mains."""
import os, re, subprocess, sys, tempfile
from pathlib import Path
from vectors import files, join, inks, diagnostics, growth

def driver(cases):
    yield '''#include "abi/trial.h"
#include <stdio.h>
#define BYTES(s) ((LaserSliceU8){(const uint8_t*)(s),sizeof(s)-1})
#define CHECK(expr) do {if ((expr)||!ok) {fprintf(stderr,"case %u failed\\n",index);return 1;}} while (0)
int main(void){
    uint32_t index=0, result=0;
    if(laser_cp_suite(&result)||result){fprintf(stderr,"private test %u failed\\n",result);return 1;}
    uint64_t words[4096]={0};
    LaserMutSliceU64 h={words,4096};
    uint32_t rgba[4]={0xff1e140a,0x32000014,0x7c1e3c5a,0xff000000};
    uint32_t pair[4]={0xff0000ff,0xffff0000};
    uint32_t single[4]={0xff070809};
    uint32_t empty[4]={0};
    bool ok;
'''
    for i,case in enumerate(cases,1):
        w,y=re.search(r'w: (\d+),y: (\d+)',case).groups()
        pixels="rgba" if 'pixels[0]=' in case else "empty"
        if 'pixels[0]=4278190335' in case: pixels='pair'
        if 'pixels[0]=4278650889' in case: pixels='single'
        yield f'index={i}; if(laser_cp_new(h,{w}u,{y}u,false,&result)||result)return 1;\n'
        for line in case.splitlines():
            if 'cp_add_image(' in line:
                dims='2,1,2' if pixels=='pair' else '2,2,4'
                name='a'
                if pixels=='single': dims,name='1,1,1','s'
                yield f'if(laser_cp_add_image(h,BYTES("{name}"),{dims},0,&result)||result)return 1;\n'
            if 'cp_replay(' in line:
                data,code,n,signature=re.search(r's: b(".*?"),expected: (\d+),count: (\d+),answer: (\d+)',line).groups()
                yield f'CHECK(laser_cp_replay(h,BYTES({data}),{code},{n},{signature}ULL,(LaserSliceU32){{{pixels},4}},&ok));\n'
    yield 'return 0;}\n'

def gradients():
    # Match the canvas opcode and its operand count in the recorded bytes.
    # Keep a whole session if any callback defines a gradient or a stop.
    import replay
    keys=[replay.bytes_k(op.to_bytes(4,'little')+n.to_bytes(4,'little'))[2:-1]
          for op,n in [(30,5),(31,7),(32,6),(33,4)]]
    cases=[t for t in replay.cases() if any(k in t for k in keys)]
    assert all(any('test_cp_'+name+'()' in t for t in cases) for name in ('extra60','extra61'))
    names='snapshot ramp_rounding zero_angle radial_sign publication revision snapshot_fit radial_zero axes coincident'.split()
    blocks=re.split(r'(?=^pub fn test_cp_)',join('oracle/private oracle/edges'),flags=re.M)
    selected=[b for b in blocks if any(b.startswith('pub fn test_cp_'+n+'()') for n in names)]
    assert len(selected)==len(names)
    return join(files+' oracle/replay')+'\n'.join(selected), cases

def full():
    import limits, replay
    src=join(files+' oracle/replay oracle/limits oracle/private oracle/edges')+diagnostics()+''.join(growth())
    src+=inks(Path('oracle/solid.txt').read_text())
    src+=''.join(limits.replay())
    tests=re.findall(r'pub fn (test_cp_\w+)\(\)',src)
    cases=replay.cases()
    names=tests+re.findall(r'pub fn (test_cp_\w+)\(\)', ''.join(cases))
    assert cases and tests and len(names)==len(set(names))==len(tests)+len(cases)
    for row in Path('oracle/mutations.tsv').read_text().splitlines():
        assert 'test_cp_'+row.split('\t')[1] in names,row
    return src,cases

def run(s):
    os.environ['S']=str(s)
    assert sys.argv[1:] in ([],['--gradient'])
    src,cases=gradients() if sys.argv[1:] else full()
    src=src.replace('\nfn cp_replay(', '\n@export_abi\npub fn cp_replay(')
    tests=re.findall(r'pub fn (test_cp_\w+)\(\)',src)
    src+='\n@export_abi\npub fn cp_suite() -> u32:\n\tfacets no_gc, fuel\n'
    for i,name in enumerate(tests,1):
        src+=f'\tif not {name}(): return {i}\n'
    src+='\treturn 0\n'
    (s/'trial.lsrk').write_text(src)
    build=subprocess.run([os.environ['LASER'],'build','trial.lsrk','--dev','--lean',
        '--emit-abi','abi','--static-lib','libtrial.a'],cwd=s,capture_output=True,text=True)
    if build.returncode:
        sys.exit((build.stdout+build.stderr)[-1500:])
    (s/'main.c').write_text(''.join(driver(cases)))
    subprocess.run(['cc','-ffp-contract=off','main.c','libtrial.a','-lm','-o','trial'],cwd=s,check=True)
    subprocess.run([str(s/'trial')],cwd=s,timeout=10,check=True)
    print(len(tests)+len(cases),'vectors and tests passed')

if __name__=='__main__':
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        run(Path(tmp))

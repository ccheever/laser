"""Instrument a disposable copy to check function and diagnostic reach."""
import json, os, re, subprocess
from pathlib import Path
src=Path('norm.lsrk').read_text()
names=re.findall(r'^(?:pub )?fn (cs_norm\w+)\(',src,re.M)
sites=[]
def error(m):
    sites.append(m[1])
    return f'cs_norm_error(edit hits:, site: {len(names)+len(sites)-1}, '+m[1]
src=re.sub(r'cs_norm_error\((edit a:, span:.*?id: b"[^"]+",)',error,src)
src=re.sub(r'(?<!fn )\b(cs_norm\w+)\((?!edit hits:)',r'\1(edit hits:, ',src)
def entry(m):
    name=m[1]
    params='edit hits: Slice[u32], '
    extra=''
    if name=='cs_norm_error':
        params+='site: u32, '
        extra='  hits[site]=1\n'
    return 'fn '+name+'('+params+m[2]+f'  hits[{names.index(name)}]=1\n'+extra
src=re.sub(r'fn (cs_norm\w+)\(([^\n]*\n(?:  facets [^\n]*\n)?)',entry,src)
out=Path('reached')
out.mkdir(exist_ok=True)
(out/'norm.lsrk').write_text(src)
program=Path(__file__).with_name('replay.c').read_text()
program=program.replace('static void *loan',f'static uint32_t hits[{len(names)+len(sites)}];\nstatic void *loan')
program=program.replace('laser_cs_normalize_merged(',f'laser_cs_normalize_merged((LaserMutSliceU32){{hits,{len(names)+len(sites)}}},')
program=program.replace('    if(laser_test_cs_norm_limits(&passed) || !passed) return 1;','')
program=program.replace('    return !count;', '    for (unsigned i=0;i<sizeof hits/sizeof *hits;i++) if (!hits[i]) printf("%u\\n",i);\n    return !count;')
(out/'reached.c').write_text(program)
subprocess.run([os.environ['LASER'],'build','norm.lsrk','--dev','--lean','--force-all-checks','--emit-abi','abi','--static-lib','libnorm.a'],cwd=out,check=True,stdout=(out/'build.log').open('w'))
subprocess.run(['cc','-I.','-ffp-contract=off','reached.c','libnorm.a','-lm','-o','reached'],cwd=out,check=True)
lines=subprocess.check_output(['./reached','../loans.bin'],cwd=out,text=True).splitlines()
print(lines[0])
missing=[(names+sites)[int(s)] for s in lines[1:]]
assert not missing,missing
result=dict(functions=len(names),diagnostic_sites=len(sites))
Path('reached.json').write_text(json.dumps(result))
print(result)

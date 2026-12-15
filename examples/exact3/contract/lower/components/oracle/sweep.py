"""Small standalone mutation joins use the same cases and shared code."""
import os,sys,subprocess
from pathlib import Path
from check import tests,join,group,root,work,parent

def single(name):
    prefix='const CL_NONE: u32=4294967295\n'
    if name=='names':
        base=['fields','text','checksum','radix','cursor']
        prefix='\n'.join(join.joined(parent/'vendor/base'/(f+'.lsrk')).expandtabs(2) for f in base)
        prefix+='\n'+join.joined(parent/'foundation/bytes.lsrk')
    tags={'names':['name'],'graph':['counts','prune'],'admission':['admit']}[name]
    cases=b'\n'.join(line for line in (root/'vectors.tsv').read_bytes().splitlines() if line.split(b'\t')[0].decode() in tags)
    suite,_=tests(cases)
    if name=='names':
        suite=suite[:suite.index('fn cl_components_unpack')]+suite[suite.index('pub fn test_cl_components_name_0'):]
    else:
        suite=suite[suite.index('fn cl_components_unpack'):]
        if name=='graph':
            suite=suite[:suite.index('fn cl_components_test_admit')]+suite[suite.index('pub fn test_cl_components_graph_guards'):]
        else:
            suite=suite[:suite.index('fn cl_components_test_graph')]+suite[suite.index('fn cl_components_test_admit'):]
            suite=suite[:suite.index('pub fn test_cl_components_graph_guards')]+suite[suite.index('pub fn test_cl_components_admit_0'):]
    path=group/'fault.lsrk'
    path.write_text(prefix+'\n'+(group/(name+'.lsrk')).read_text()+'\n'+suite)
    return subprocess.call([os.environ['LASER'],'test',path],cwd=group)

if __name__=='__main__':
    if 'KMUTATE_ROOT' in os.environ: sys.exit(single(sys.argv[1]))
    os.environ['CL_PARENT']=str(parent)
    for n in sys.argv[1:]:
        cmd='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/sweep.py '+n
        result=subprocess.run(['kmutate',n+'.lsrk','--root','.', '--run',cmd,'--out',str(work/(n+'.tsv'))],cwd=group)
        if result.returncode and not (work/(n+'.tsv')).exists():sys.exit(result.returncode)

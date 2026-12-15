"""Small standalone mutation joins use the same cases and shared code."""
import os,sys,subprocess
from pathlib import Path
from check import tests,join,group,root,work,parent

def single(name):
    prefix='const CL_NONE: u32=4294967295\n'
    if name in ('names','projection','frames'):
        base=['fields','text','checksum','radix','cursor']
        prefix='\n'.join(join.joined(parent/'vendor/base'/(f+'.lsrk')).expandtabs(2) for f in base)
        prefix+='\n'+join.joined(parent/'foundation/bytes.lsrk')
    if name=='sharing':
        operand=join.joined(parent/'foundation/operand.lsrk').split('@export_abi')[0]
        prefix=join.joined(parent/'types.lsrk')+'\n'+prefix+operand
    tags={'derives':['derive'],'style':['style'],'frames':['view'],'sharing':['reads','buckets'],'projection':['instances','base'],'names':['name'],'graph':['counts','prune'],'admission':['admit']}[name]
    cases=b'\n'.join(line for line in (root/'vectors.tsv').read_bytes().splitlines() if line.split(b'\t')[0].decode() in tags)
    suite,_=tests(cases)
    if name=='names':
        suite=suite[:suite.index('fn cl_components_unpack')]+suite[suite.index('pub fn test_cl_components_name_0'):]
    else:
        suite=suite[suite.index('fn cl_components_unpack'):]
        if name in ('sharing','projection','frames','style','derives'):
            marker='fn cl_components_test_reads' if name=='sharing' else 'fn cl_components_test_instances'
            if name=='derives': marker='fn cl_components_test_derive'
            if name=='style': marker='fn cl_components_test_style'
            if name=='frames': marker='fn cl_components_test_view'
            suite=suite[:suite.index('fn cl_components_test_graph')]+suite[suite.index(marker):]
        elif name=='graph':
            suite=suite[:suite.index('fn cl_components_test_admit')]+suite[suite.index('pub fn test_cl_components_graph_guards'):suite.index('pub fn test_cl_components_solo')]+suite[suite.index('pub fn test_cl_components_counts_0'):]
        else:
            suite=suite[:suite.index('fn cl_components_test_graph')]+suite[suite.index('fn cl_components_test_admit'):]
            suite=suite[:suite.index('pub fn test_cl_components_graph_guards')]+suite[suite.index('pub fn test_cl_components_solo'):]
    path=group/'fault.lsrk'
    path.write_text(prefix+'\n'+(group/(name+'.lsrk')).read_text()+'\n'+suite)
    return subprocess.call([os.environ['LASER'],'test',path],cwd=group)

if __name__=='__main__':
    if 'KMUTATE_ROOT' in os.environ: sys.exit(single(sys.argv[1]))
    os.environ['CL_PARENT']=str(parent)
    for n in sys.argv[1:]:
        cmd='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/sweep.py '+n
        result=subprocess.run(['kmutate',n+'.lsrk','--root','.', '--timeout','40', '--run',cmd,'--out',str(work/(n+'.tsv'))],cwd=group)
        if result.returncode and not (work/(n+'.tsv')).exists():sys.exit(result.returncode)

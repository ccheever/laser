"""Small standalone mutation joins use the same cases and shared code."""
import os,sys,subprocess
from pathlib import Path
from check import tests,join,group,root,work,parent

def single(name):
    prefix='const CL_NONE: u32=4294967295\n'
    if name in ('design_cache','plan_rows','svg_calls','publication_calls','file_names','shape_runs','equality_calls','component_scope','providers','scope_reads','families','documents','checked_types'):
        from seams import providers,additions
        path=group/(name+'.lsrk')
        from cli import reachable
        import re
        code=providers(parent,[path],True)+join.joined(path)+'\n'+(root/path.name).read_text()
        code+='\n'+additions(parent,[path],code,True)
        if name=='documents':
            from seams import document_fixture
            code=code.replace('// FILE_FIXTURE',document_fixture(parent))
        cases=re.findall(r'pub fn (test_cl_components_\w+)\(',code)
        assert cases
        (group/'fault.lsrk').write_text(reachable(code,cases))
        return subprocess.call([os.environ['LASER'],'test','fault.lsrk'],cwd=group)
    if name in ('visits','thunks','class_rows','subjects'):
        from seams import imports
        path=group/(name+'.lsrk')
        code=imports(parent,group,[path])+prefix+join.joined(path)+'\n'+(root/path.name).read_text()
        path=group/'fault.lsrk'
        path.write_text(code)
        return subprocess.call([os.environ['LASER'],'test',path],cwd=group)
    if name in ('names','projection','frames','contexts','calls','regions','catalog','directory','preparation','registry','vertices'):
        base=['fields','text','checksum','radix','cursor']
        prefix='\n'.join(join.joined(parent/'vendor/base'/(f+'.lsrk')).expandtabs(2) for f in base)
        prefix+='\n'+join.joined(parent/'foundation/bytes.lsrk')
    if name in ('catalog','directory','preparation','registry','vertices'):
        prefix+='\n'+join.joined(parent/'types.lsrk')
        if name=='registry':
            prefix+='\n'+join.joined(parent/'foundation/operand.lsrk').split('@export_abi')[0]
            for dep in ['catalog','sharing']:prefix+='\n'+join.joined(group/(dep+'.lsrk'))
        path=group/'fault.lsrk'
        path.write_text(prefix+'\n'+join.joined(group/(name+'.lsrk'))+'\n'+(root/(name+'.lsrk')).read_text())
        if name in ('catalog','directory','registry','vertices'):
            # Local fixed arrays cannot be loaned as imported record
            # slices. Run the same K cases plus real writes via the ABI.
            import re
            source=path.read_text()
            cases=re.findall(r'pub fn (test_cl_components_\w+)\(',source)
            path.write_text(source.replace('pub fn test_','@export_abi\npub fn test_'))
            status=subprocess.call([os.environ['LASER'],'build',path,'--release','--lean','--static-lib','libfault.a','--emit-abi','abi'],cwd=group)
            if status: return status
            tests=''.join('assert!(ffi::'+case+'().unwrap());' for case in cases)
            typed=(root/'typed.rs').read_text() if name=='directory' else 'fn check_publication(){}'
            (group/'typed.rs').write_text('include!("abi/fault.rs");\n'+typed+'fn main(){check_publication();'+tests+'}')
            status=subprocess.call(['rustc','--edition=2021','typed.rs','-L','.','-lstatic=fault'],cwd=group)
            if status:return status
            return subprocess.call(['./typed'],cwd=group)
        return subprocess.call([os.environ['LASER'],'test',path],cwd=group)
    if name=='policy':
        from mutate import function
        prefix+='\n'+function((group/'derives.lsrk').read_text(),'cl_components_free')
    if name=='regions':
        prefix+='\n'+join.joined(parent/'vendor/plan/types.lsrk').expandtabs(2)+'\n'+join.joined(parent/'tags/validation.lsrk')+'\n'+join.joined(parent/'styles/fold_budget.lsrk')
    if name=='calls':
        from folds import overrides
        prefix+='\n'+overrides(parent)
    if name=='sharing':
        operand=join.joined(parent/'foundation/operand.lsrk').split('@export_abi')[0]
        prefix=join.joined(parent/'types.lsrk')+'\n'+prefix+operand
    tags={'policy':['literal'],'regions':['key'],'calls':['call'],'contexts':['context'],'derives':['derive'],'style':['style'],'frames':['view'],'sharing':['reads','buckets'],'projection':['instances','base'],'names':['name'],'graph':['counts','prune'],'admission':['admit']}[name]
    cases=b'\n'.join(line for line in (root/'vectors.tsv').read_bytes().splitlines() if line.split(b'\t')[0].decode() in tags)
    suite,_=tests(cases)
    if name=='names':
        suite=suite[:suite.index('fn cl_components_unpack')]+suite[suite.index('pub fn test_cl_components_name_0'):]
    else:
        suite=suite[suite.index('fn cl_components_unpack'):]
        if name in ('sharing','projection','frames','style','derives','contexts','calls','regions','policy'):
            marker='fn cl_components_test_reads' if name=='sharing' else 'fn cl_components_test_instances'
            if name=='derives': marker='fn cl_components_test_derive'
            if name=='contexts': marker='fn cl_components_test_context'
            if name=='calls': marker='fn cl_components_test_call'
            if name=='regions': marker='fn cl_components_test_key'
            if name=='policy': marker='pub fn test_cl_components_literal_guards'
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
        previous=(work/(n+'.tsv')).stat().st_mtime_ns if (work/(n+'.tsv')).exists() else 0
        result=subprocess.run(['kmutate',n+'.lsrk','--root','.', '--timeout','600', '--run',cmd,'--out',str(work/(n+'.tsv'))],cwd=group)
        if not (work/(n+'.tsv')).exists() or (work/(n+'.tsv')).stat().st_mtime_ns==previous: sys.exit(result.returncode or 1)

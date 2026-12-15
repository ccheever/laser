"""Install generated K bindings and forwarding methods in a disposable tree."""
from pathlib import Path
import os, re, shutil

here = Path(__file__).resolve().parent

def integrate(work,run):
    tree = Path(os.environ['RUST_TREE']).resolve()
    overlay = work/'origin'
    if overlay.exists():
        shutil.rmtree(overlay)
    shutil.copytree(tree,overlay,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    lower = overlay/'contract/lower/src'
    install(lower)
    os.environ['RUST_TEST_THREADS']='2'
    results = {}
    for package in ('contract-lower','exact-engine-origin'):
        trace = work/(package+'.trace')
        trace.unlink(missing_ok=True)
        selection=trace.with_suffix('.selection')
        selection.unlink(missing_ok=True)
        os.environ['CL_SITES_TRACE']=str(trace)
        os.environ['CL_SELECTION_TRACE']=str(selection)
        command = ['cargo','test','--offline','--locked','--no-fail-fast','-p',package]
        log = run(package,*command,cwd=overlay)
        tests = re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
        passed,failed,ignored = [sum(map(int,x)) for x in zip(*tests)]
        assert passed and not failed and trace.exists() and selection.exists()
        results[package] = dict(command=' '.join(command), passed=passed, failed=failed,
                                ignored=ignored, reached=[trace.read_text(),selection.read_text()])
        print(package,results[package],flush=True)
        if package=='contract-lower':
            for file,prefix in [('selection.rs','selection::tests::'),('sites/region_tests.rs','sites::region_tests::')]:
                cases=re.findall(r'#\[test\]\s+fn (\w+)',(tree/'contract/lower/src'/file).read_text())
                assert cases and all('test '+prefix+case+' ... ok' in log for case in cases)
            path=re.search(r'Running tests/operand_limits.rs \((.*)\)',log).group(1)
            limits=run('width',path,'--ignored','--test-threads=1',cwd=lower.parent)
            count=ignored_passes(limits,ignored)
            results['operand_limits']=dict(command='operand_limits --ignored --test-threads=1',
                                            passed=count,failed=0,ignored=0)
    results['origin_model']=model_sessions(work,run)
    return results

def ignored_passes(log,expected):
    count=int(re.search(r'test result: ok\. (\d+) passed; 0 failed; 0 ignored',log).group(1))
    assert count==expected>0
    return count

def model_sessions(work,run):
    log=(work/'exact-engine-origin.log').read_text()
    path=re.search(r'Running tests/origin_model.rs \((.*)\)',log).group(1)
    os.environ['ORIGIN_MODEL_SEED']='1243'
    result=run('model_sessions',path,'--ignored','--test-threads=1',cwd=work/'origin/engine/origin')
    count=ignored_passes(result,len(re.findall(r'^test .*? \.\.\. ignored',log,re.M)))
    return dict(command='ORIGIN_MODEL_SEED=1243 origin_model --ignored --test-threads=1',
                passed=count,failed=0,ignored=0)

def install(lower):
    sites = lower/'sites.rs'
    old = sites.read_text()
    types = old[:old.index('impl CaptureSites')] + old[old.index('#[derive(Default, Debug, Clone)]'):old.index('impl Origin')]
    tests = old[old.index('#[cfg(test)]\n#[path'):]
    types=types.replace('use exact_plan::{BindingKind, BindingsRow};','use exact_plan::BindingsRow;')
    sites.write_text(types+(here/'sites.rs').read_text()+'\nimpl Sites {\n'+(here/'regions.rs').read_text()+'\n}\n'+tests)
    selection = lower/'selection.rs'
    old = selection.read_text()
    def before(a,b):
        return old[old.index(a):old.index(b,old.index(a))]
    types = (before('//!','// Visit result leaves')+
             before('#[derive(Debug, Clone)]\npub(crate) struct Pending',"impl<'a> Lowerer")+
             before('/// An authored attribute and','/// Index own attributes'))
    tests = old[old.index('#[cfg(test)]\nmod tests'):]
    shutil.copyfile(here/'projection.rs',lower/'sites_projection.rs')
    for item in ['use crate::tags::AttrTarget;',', UnOp','use exact_kernel_style::StyleId;', 'Arg, ', '    bytes::Reader,','BindingKind, ', 'Opcode, ']:
        types=types.replace(item,'')
    selection.write_text(types+'\n#[path="sites_projection.rs"] mod projection;\n'+
                         (here/'choices.rs').read_text()+(here/'arms.rs').read_text()+tests)

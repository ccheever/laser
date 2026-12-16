"""The debug container tests bypass admission and drive CoreSession directly."""
import collections, re, shutil
from pathlib import Path
from adapter.overlay import body

def containers(work,rust,laser,run,libs):
    target=work/'container'
    target.mkdir(exist_ok=True)
    shutil.copy('vendor/core-layout/leaf.lsrk',target)
    (target/'abi').mkdir(exist_ok=True)
    run(1,laser,'build','leaf.lsrk','--release','--lean','--emit-abi','abi','--static-lib','abi/libclassifier.a',cwd=target)
    run(2,'rustc','--edition=2021','--crate-type=rlib','--crate-name','classifier','abi/leaf.rs','-L','abi','-lstatic=classifier',cwd=target)
    shutil.copytree(rust/'engine/core-layout/src',target/'layout',dirs_exist_ok=True)
    leaf=target/'layout/leaf.rs'
    text=body(leaf.read_text(),'pub(crate) fn is_measured_leaf','''
        let answer=classifier::ffi::cl_measured(kind as u32).unwrap();
        eprintln!("classifier {} {}",kind as u32,answer);
        answer''')
    leaf.write_text(body(text,'fn natural_block_is_final','''
        let custom=self.measurer.borrow().uses_custom_measurer();
        let answer=classifier::ffi::cl_natural_final(self.kind as u32,custom).unwrap();
        eprintln!("final {} {} {}",self.kind as u32,custom,answer);
        answer'''))
    def compile(args,names):
        paths=[]
        for parent in sorted({lib.parent for lib in libs.values()}):
            paths+=['-L','dependency='+str(parent)]
        for name in names.split(): paths+=['--extern',name+'='+str(libs[name])]
        cmd=['rustc','--edition=2021',*args.split(),'-L','dependency=.']
        run(2,*cmd,*paths,cwd=target,label=' '.join(cmd)+' $TEST_LIBS')
    compile('--crate-type=rlib --crate-name=layout_probe layout/lib.rs --extern classifier=libclassifier.rlib',
            'exact_core exact_scene exact_layout exact_layout_block exact_layout_flex exact_layout_grid exact_text exact_text_balance')
    shutil.copy(rust/'engine/core-plan/tests/container_link.rs',target)
    compile('--test container_link.rs --extern exact_core_layout=liblayout_probe.rlib',
            'contract exact_core exact_core_plan exact_core_link')
    cases=re.findall(r'^fn (one_leaf_\w+|host_measurements_\w+)\(', (target/'container_link.rs').read_text(),re.M)
    assert len(cases)==2
    for case in cases:
        proc,row=run(2,'./container_link','--exact',case,'--nocapture',cwd=target)
        calls=collections.Counter(re.findall(r'^(?:classifier|final) [^\n]+',proc.stderr,re.M))
        assert '1 passed' in proc.stdout and calls,case
        row.update(passed=1,provider_calls=dict(sorted(calls.items())))

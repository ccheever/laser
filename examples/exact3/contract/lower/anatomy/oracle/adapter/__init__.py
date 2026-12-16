"""Install only in the disposable lower source tree."""
from pathlib import Path
import fcntl,hashlib,os,re,shutil
here=Path(__file__).resolve().parent

def replace(path,start,body):
    old=path.read_text()
    first=old.index(start)
    last=old.index('\n}',first)+2
    path.write_text(old[:first]+body+old[last:])

def use_leaves(path, count):
    source=path.read_text()
    source,n=re.subn(r'let mut leaves = Vec::new\(\);\s*crate::theme::leaves\(([^,]+), &mut Vec::new\(\), &mut leaves\);',
                     r'let leaves = super::anatomy_leaves(\1);',source)
    assert n==count
    path.write_text(source)

def install(lower):
    a=lower/'anatomy.rs'
    a.write_text(a.read_text().replace('use crate::{tags, LowerError, Lowerer};',
                                        'use crate::{LowerError, Lowerer};'))
    replace(a,'fn holds(','''fn holds(group:&str,id:StyleId)->bool {
        let mask=cl_ffi::cl_anatomy_group(group.as_bytes()).unwrap();
        cl_ffi::cl_anatomy_groups_for(id as u32).unwrap() & mask != 0
    }''')
    replace(a,'fn control_rows(','''fn control_rows(button:bool,id:StyleId)->bool {
        cl_ffi::cl_anatomy_control_rows(button,id as u32,crate::controls::native_row(id)).unwrap()
    }''')
    replace(a,'fn word(','''fn word(name:&str)->bool {
        cl_ffi::cl_anatomy_word(name.as_bytes()).unwrap()
    }''')
    replace(a,'fn reads(',(here/'reads.rs').read_text())
    replace(a,'pub(crate) fn rows_of(',(here/'rows.rs').read_text())
    replace(lower/'anatomy/library.rs','fn knob(','''fn knob(id:StyleId)->bool {
        cl_ffi::cl_anatomy_library_knob(id as u32).unwrap()
    }''')
    a.write_text(a.read_text()+'\n'+(here/'input.rs').read_text()+(here/'leaves.rs').read_text())
    use_leaves(lower/'anatomy/library.rs',3)
    from . import view
    view.install(a)
    membership(a)
    replace(a,'pub(crate) fn param_lines(',(here/'param_lines.rs').read_text())
    platform=lower/'anatomy/platform.rs'
    text=platform.read_text()
    start=text.index('    fn viewport(')
    end=text.index('\n    }',start)+6
    platform.write_text(text[:start]+(here/'viewport.rs').read_text()+text[end:])
    slot=lower/'anatomy/slot.rs'
    use_leaves(slot,1)
    text=slot.read_text()
    start=text.index('let classes = super::classes(attrs)')
    end=text.index('for a in classes.chain(attrs.iter()) {',start)
    text=text[:start]+text[end:].replace('for a in classes.chain(attrs.iter()) {','for a in slot_attributes(file, attrs) {',1)
    slot.write_text(text+'\n'+(here/'styles.rs').read_text()+(here/'slot_attrs.rs').read_text())
    project=(here.parent/'vectors.rs').read_text().split('fn project(',1)[1].split('fn emit(',1)[0]
    replace(slot,'pub fn reach(', (here/'reach.rs').read_text()+'\nfn project('+project.replace('&Folding','&exact_forma::Folding'))

def overlay(tree,dst,components):
    dst.mkdir(exist_ok=True)
    for p in tree.iterdir():
        target=dst/p.name
        if p.name==components[0]:
            if len(components)>1:
                overlay(p,target,components[1:])
            else:
                if target.exists(): shutil.rmtree(target)
                shutil.copytree(p,target,symlinks=True)
        elif p.name not in ('.git','target') and not target.is_symlink():
            if p.name in ('Cargo.lock','Cargo.toml'): shutil.copyfile(p,target)
            else: target.symlink_to(p,target_is_directory=p.is_dir())

def integrate(work,run,abi,lib):
    tree=Path(os.environ['RUST_TREE']).resolve()
    # Cargo does not track the external static library supplied by the
    # wrapper. A new ABI or archive must give the overlay a new identity.
    digest=hashlib.sha256((work/abi).read_bytes())
    digest.update((work/('lib'+lib+'.a')).read_bytes())
    with (work/'adapter.lock').open('a') as lock:
        fcntl.flock(lock,fcntl.LOCK_EX)
        return run_overlay(work,run,abi,lib,tree,work/('overlay-'+digest.hexdigest()))


def run_overlay(work,run,abi,lib,tree,temp):
    from . import seeds
    candidate=work/'candidate'
    overlay(tree,candidate,['contract','lower'])
    install(candidate/'contract/lower/src')
    seeds.instrument(candidate/'contract/lower/src')
    # Keep unchanged source files in place for Cargo. Always rerun
    # the tests, even when every compilation unit is still current.
    def contents(folder):
        return {p.relative_to(folder): p.read_bytes() for p in folder.rglob('*') if p.is_file()}
    if (not temp.exists() or contents(candidate/'contract/lower')!=contents(temp/'contract/lower')
        or (candidate/'Cargo.lock').read_bytes()!=(temp/'Cargo.lock').read_bytes()
        or (candidate/'Cargo.toml').read_bytes()!=(temp/'Cargo.toml').read_bytes()):
        if temp.exists(): shutil.rmtree(temp)
        candidate.rename(temp)
    else:
        shutil.rmtree(candidate)
    run('rustc','--edition=2024','--crate-name','cl_ffi','--crate-type=rlib',
        abi,'-L','.', '-l','static='+lib)
    old=os.environ.copy()
    results={'membership_sweep': membership_sweep(), 'limits': limits(tree,work,run,lib)}
    try:
        os.environ.pop('ANATOMY_SEED',None)
        os.environ.update(ANATOMY_FFI=str(work),RUSTC_WRAPPER=str(here/'wrapper.py'),
                          RUST_TEST_THREADS='2',CARGO_PROFILE_TEST_DEBUG='0',
                          CARGO_TARGET_DIR=str((work/'it-target').resolve()))
        for package in ('contract-lower','exact-core-eval'):
            trace=work/(package+'.trace')
            trace.write_bytes(b'')
            os.environ['ANATOMY_TRACE']=str(trace)
            command=['cargo','test','--offline','--locked','--no-fail-fast','-p',package]
            log=run(*command,cwd=temp,log=package+'.log')
            rows=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
            passed,failed,ignored=[sum(map(int,x)) for x in zip(*rows)]
            calls=trace.stat().st_size
            print(package,passed,failed,ignored,calls,flush=True)
            if not passed or failed: raise RuntimeError(package)
            results[package]=dict(passed=passed,failed=failed,ignored=ignored,k_rows_calls=calls)
        results["contract_cli_subset"]=cli_tests(work,run,temp)
        results["refused_adapter_seeds"]=seeds.verify(run)
    finally:
        os.environ.clear()
        os.environ.update(old)
    return results


def cli_tests(work, run, overlay):
    """Use the same contract dev dependency as exact-core-eval's tests."""
    import json
    source=overlay/'contract/cli/tests/it'
    modules=['anatomy','anatomy_slot','library_rules']
    harness=work/'cli_anatomy.rs'
    harness.write_text(''.join(
        f'#[path={json.dumps(str(source/(m+".rs")))}] mod {m};\n' for m in modules))
    cargo=run('cargo','test','--offline','--locked','-p','exact-core-eval',
              '--no-run','--message-format=json',cwd=overlay,log='cli-artifacts.log')
    paths=set()
    libs={}
    for line in cargo.splitlines():
        if not line.startswith('{'): continue
        item=json.loads(line)
        if item['reason']!='compiler-artifact': continue
        for file in item['filenames']:
            paths.add(Path(file).parent)
            if file.endswith('.rlib'):
                libs[item['target']['name']]=file
    args=['rustc','--edition=2021','--test',harness.name,'-o','cli_anatomy',
          '-L','dependency=.']
    for directory in sorted(paths):
        args+=['-L','dependency='+str(directory)]
    for lib in ['contract','contract_lower','contract_syntax','exact_forma','serde_json']:
        args+=['--extern',lib+'='+libs[lib]]
    run(*args,log='cli-build.log')
    trace=work/'cli.trace'
    trace.write_bytes(b'')
    os.environ['ANATOMY_TRACE']=str(trace)
    log=run('./cli_anatomy',log='cli-tests.log')
    passed,failed,ignored=map(int,re.search(
        r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',log).groups())
    calls=trace.stat().st_size
    if not passed or failed or not calls: raise RuntimeError('contract anatomy tests')
    print('contract anatomy',passed,failed,ignored,calls,flush=True)
    return dict(modules=modules,passed=passed,failed=failed,ignored=ignored,k_rows_calls=calls)

def limits(tree,work,run,lib):
    source=(tree/'contract/lower/src/anatomy.rs').read_text()
    start=source.index('fn word(')
    word=source[start:source.index('\n}',start)+2]
    groups=next(line for line in source.splitlines() if line.startswith('pub const GROUPS:'))
    slot=(tree/'contract/lower/src/anatomy/slot.rs').read_text()
    start=slot.index('pub fn denied(')
    unread=next(line for line in slot[start:].splitlines() if 'let unread =' in line)
    branch=slot.index('match det.is_finite()',start)
    end=slot.index('\n            }',branch)
    reference=('fn reference_det(row:&str,v:&str,det:f64)->Option<String>{\n'
               +unread+'\n'+slot[branch:end]+'\n}\n')
    from private import package_filter
    desc=source[source.index('pub fn described('):]
    expr=desc[desc.index('    let library ='):desc.index('    let chain =')]
    reference+=package_filter(source)
    reference+='fn reference_flags(c:&Component,file:&File,parts:u8)->u8{\n'+expr
    reference+='u8::from(library)+2*u8::from(c.slot && library)+4*parts}\n'
    reference+=(here.parent/'membership_limits.rs').read_text()
    (work/'limits.rs').write_text(reference+groups+'\n'+word+'\n'+(here.parent/'limits.rs').read_text())
    run('rustc','--edition=2024','-O','limits.rs','-o','limits','-L','.', '-l','static='+lib)
    storage,words,determinants,membership=map(int,run('./limits',log='limits.log').split())
    params,hosts=parameter_limits(work,run,lib,source,slot)
    return dict(storage=storage,word=words,group=words,determinant=determinants,membership=membership,
                parameters=params,slot_hosts=hosts)


def membership(path):
    replace(path,'pub(crate) fn platform(','''pub(crate) fn platform(file: &File) -> Vec<LowerError> {
        let (_, selected) = anatomy_selection(file, &file.components);
        platform::check(file, &selected)
    }''')
    text=path.read_text().replace('for e in platform(file) {','''let (flags, selected) = anatomy_selection(file, &file.components);
        for e in platform::check(file, &selected) {''')
    start=text.index('        for c in &file.components {',text.index('fn check_anatomy('))
    end=text.index('            if library {',start)
    text=text[:start]+'''        for (c, flags) in file.components.iter().zip(flags) {
            let library = flags & 1 != 0;
'''+text[end:]
    text=text.replace('if library && c.slot {','if flags & 2 != 0 {')
    text=text.replace('if c.anatomy.is_empty() {','if flags & 4 == 0 {')
    start=text.index('    let library = c',text.index('pub fn described('))
    end=text.index('        slot::chain(c, file)',start)
    text=text[:start]+'''    let (flags, _) = anatomy_selection(file, std::slice::from_ref(c));
    let library = flags[0] & 1 != 0;
    let chain = if flags[0] & 2 != 0 {
'''+text[end:]
    path.write_text(text+'\n'+(here/'membership.rs').read_text()+(here/'selection.rs').read_text())


def parameter_limits(work, run, lib, source, slot):
    import json
    start=source.index('pub(crate) fn param_lines(')
    original=source[start:source.index('\n}',start)+2]
    start=slot.index('fn is_svg(')
    original+='\n'+slot[start:slot.index('\n}',start)+2]
    (work/'param_limits.rs').write_text(original+'\n'+(here.parent/'param_limits.rs').read_text()
                                       +(here.parent/'host_limits.rs').read_text())
    shutil.copyfile(here/'param_lines.rs',work/'param_lines.rs')
    dirs=set()
    libs={}
    for line in (work/'cargo.log').read_text().splitlines():
        if not line.startswith('{'): continue
        item=json.loads(line)
        if item['reason']!='compiler-artifact': continue
        for path in item['filenames']:
            dirs.add(Path(path).parent)
            if path.endswith('.rlib'): libs[item['target']['name']]=path
    args=['rustc','--edition=2024','-Cpanic=abort','-O','param_limits.rs','-o','param_limits',
          '-L','.', '-l','static='+lib]
    for name in ('contract_lower','contract_syntax','exact_forma'):
        args+=['--extern',name+'='+libs[name]]
    for path in sorted(dirs):
        args+=['-L','dependency='+str(path)]
    run(*args)
    return map(int,run('./param_limits',log='param_limits.log').split())


def membership_sweep():
    import csv, json
    from naming_mutations import prepare, hashes
    root=here.parent
    expected=json.loads((root/'membership-hashes.json').read_text())
    if expected!=hashes(prepare()):
        raise RuntimeError('membership sweep inputs changed. Run python3 -B oracle/naming_mutations.py')
    report=root/'membership-mutations.tsv'
    with report.open() as stream:
        rows=list(csv.DictReader(stream,delimiter='\t'))
    if not rows or any(r['file']!='membership.lsrk' or r['result']!='refused' for r in rows):
        raise RuntimeError('check membership mutation results')
    return dict(refused=len(rows),inputs=expected,sha256=hashlib.sha256(report.read_bytes()).hexdigest())

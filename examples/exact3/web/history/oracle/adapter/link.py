import os, re, shutil, subprocess, sys
from pathlib import Path
from collections import Counter

def install(work, rust, run):
    dest=work/'linked'
    if not dest.exists():
        shutil.copytree(rust,dest,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    # The pin is distributed as an archive. omitted.rs uses git ls-files
    # for app digests. Give the scratch copy an index of the supplied apps.
    # The dependent writes two JSON reports here even with CARGO_TARGET_DIR set.
    (dest/'target').mkdir(exist_ok=True)
    if not (dest/'.git').exists():
        run('git','init','-q',cwd=dest)
        run('git','add','-f','--','apps',cwd=dest)
    src=dest/'web/src'
    original=rust/'web/src'
    parts=re.split(r'^// @(\w+) (\w+)\n',Path('oracle/adapter/bodies.rs').read_text(),flags=re.M)
    changed={}
    for mod,name,body in zip(parts[1::3],parts[2::3],parts[3::3]):
        file=mod+'.rs'
        text=changed.get(file,(original/file).read_text())
        start=text.index('{',re.search(r'fn '+name+r'(?:<[^>]+>)?\(',text).start())+1
        end=text.index('\n    }' if mod=='web_settings' else '\n}',start)
        changed[file]=text[:start]+'\nuse crate::{history_input::Input,history_ffi::ffi};\n'+body+text[end:]
    key='route_instances.rs'
    text=changed[key]
    a=text.index('    let mut depths =')
    b=text.index('    if !plan.facts.flat_view.get()')
    text=text[:a]+"""    let depth_row=crate::history_input::Input::depths(plan,slots,enabled(plan))
        .bytes(crate::history_ffi::ffi::web_instance_depths,"instance_depths");
    let framed_slots=depth_row[0]!=0;
    let depths=std::str::from_utf8(&depth_row[2..]).unwrap();
"""+text[b:]
    a=text.index('    let locals =')
    b=text.index('    if locals {')
    changed[key]=text[:a]+"    let locals=depth_row[1]!=0;\n"+text[b:].replace('json!(depths)','depths')
    for f,text in changed.items():
        (src/f).write_text(text)
    (src/'web_settings.rs').write_text(changed['web_settings.rs']+'\n'+Path('oracle/adapter/settings.rs').read_text())
    with (src/'route_scroll.rs').open('a') as f: f.write('\n'+Path('oracle/adapter/scroll.rs').read_text()+Path('oracle/adapter/svg.rs').read_text())
    with (src/'route_split.rs').open('a') as f: f.write('\n'+Path('oracle/adapter/split.rs').read_text())
    glue='\n'.join(Path('oracle/adapter',s+'.rs').read_text() for s in ['input','forward'])
    (src/'lib.rs').write_text((original/'lib.rs').read_text()+'\nextern crate history_ffi;\nmod history_input {\n'+glue+'\n}\n')
    run('rustc','--edition=2021','--crate-type=rlib','--crate-name','history_ffi','-O','-L','native='+str(work),'-l','static=history',work/'history.rs','-o',work/'libhistory_ffi.rlib')
    build=dest/'web/build.rs'
    build.write_text((rust/'web/build.rs').read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}", env!("HISTORY_LIB"));
    println!("cargo:rerun-if-changed={}/libhistory_ffi.rlib", env!("HISTORY_LIB"));'''))
    return dest

def integrate(work,rust,run,phase,clean,focused=False):
    dest=install(work,rust,run)
    env=dict(os.environ,CARGO_TARGET_DIR=str(work/'linked-target'),HISTORY_LIB=str(work),RUST_TEST_THREADS='2',
             NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    failures=[]
    phase['scope']='library, back_hint, multi_window_1212, mechanism_matrix and omitted' if focused else 'full'
    phase['rustc']=run('rustc','--version').strip()
    for pkg in ['exact-static-web','exact-web-routes-check']:
        args=['cargo','test','--offline','--locked','--no-fail-fast','-p',pkg]
        if focused and pkg=='exact-static-web':
            args+=['--test','back_hint','--test','multi_window_1212','--test','mechanism_matrix','--test','omitted','--lib']
        phase['commands'].append(' '.join(args))
        path=work/(pkg+'.log')
        trace=work/(pkg+'.calls')
        trace.write_text('')
        with path.open('w') as f:
            p=subprocess.run(args,cwd=dest,env=dict(env,HISTORY_CALLS=str(trace)),stdout=f,stderr=subprocess.STDOUT)
        text=path.read_text()
        counts=summarize(text)
        calls=Counter(line.split('\t')[-1] for line in trace.read_text().splitlines())
        phase[pkg]=dict(exit=p.returncode,calls=calls,**counts)
        if pkg=='exact-static-web':
            probe=re.findall(r'^fn (\w+)\(', (rust/'web/tests/back_hint.rs').read_text(),re.M)
            traces=Counter(line.split('\t')[0] for line in trace.read_text().splitlines())
            phase['back_hint']={name:traces[name] for name in probe}
        print(pkg,phase[pkg],flush=True)
        if p.returncode or not calls or not counts.get('passed'):
            failures.append(pkg)
            details='\n'.join(s for s in text.splitlines() if not (s.startswith('test ') and (' ... ok' in s or ' ... ignored' in s)) and not s.startswith('   Compiling'))
            f=Path('oracle')/(('focused-' if focused else '')+pkg+'.log.txt')
            f.write_text(clean(details)+'\n')
            phase[pkg]['diagnostics']=str(f)
    batch=work/'batch'
    if batch.exists(): shutil.rmtree(batch)
    batch.mkdir()
    calls=work/'turn.calls'
    calls.write_text('')
    env.update(EXACT_ROUTED_TURN_DIR=str(batch),HISTORY_CALLS=str(calls))
    phase['routed']=[]
    for kind in ['publish','journeys']:
        args=['bun',Path('oracle/batch.mjs').resolve(),kind]
        phase['commands'].append('bun oracle/batch.mjs '+kind)
        calls.write_text('')
        shape=run(*args,cwd=dest,env=env).strip()
        args=['cargo','test','--offline','--locked','-p','exact-static-web','--test','routed_turn_differential','--','--ignored','--nocapture']
        phase['commands'].append(' '.join(args))
        log=run(*args,cwd=dest,env=env)
        assert '1 passed' in log and (kind=='journeys' or calls.stat().st_size)
        phase['routed'].append(dict(kind=kind,batch=shape,log=clean(log),calls=len(calls.read_text().splitlines())))
    if failures: raise RuntimeError('linked tests failed: '+str(failures))


def summarize(text):
    counts=Counter()
    for section in re.split(r'(?m)(?=^ +(?:Running [^\n]+\.rs \(|Doc-tests ))',text):
        matches=re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',section)
        if matches:
            counts.update(dict(zip(['passed','failed','ignored'],map(int,matches[-1]))))
    counts['failures']=sorted(re.findall(r'^test (.+) \.\.\. FAILED$',text,re.M))
    return dict(counts)

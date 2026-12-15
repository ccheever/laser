"""Stage an instrumented reference or a runtime adapter, never edit RUST_TREE."""
import os, shutil, re, subprocess
from pathlib import Path
from collections import Counter

def install(src, capture):
    path=src/'shapes.rs'
    s=path.read_text()
    at=s.index('    pub fn declare(')
    end=s.index('    pub fn declare_named(',at)
    body=s[at:end]
    signature=body[:body.index('{')+1]
    if capture:
        replacement=signature+'''
        let n=self.bodies.len() as u32;
        let name=self.stock_declare(params,body);
        crate::observe::record(1,&[n],&[params,body],&format!("{name}\\n{}",self.bodies.last().unwrap()));
        name
    }
'''+body.replace('fn declare(', 'fn stock_declare(')
    else:
        replacement=signature+'''
        let data=crate::shapes_bridge::emit(1,&[self.bodies.len() as u32],&[params,body]);
        let (name,decl)=data.split_once('\\n').unwrap();
        self.bodies.push(decl.into());
        name.into()
    }
'''
    path.write_text(s[:at]+replacement+s[end:])

def prepare(work, capture, run):
    tree=work/'workspace'
    rust=Path(os.environ['RUST_TREE'])
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    web=tree/'web'
    shutil.copytree(rust/'web/src',web/'src',dirs_exist_ok=True)
    lib=web/'src/lib.rs'
    if capture:
        shutil.copy('oracle/observe.rs',web/'src')
        lib.write_text(lib.read_text()+'\nmod observe;\n')
    else:
        run('rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','shapes_bridge',
            '-L','native='+str(work),'-l','static=shapes','oracle/adapter/bridge.rs','-o',
            work/'libshapes_bridge.rlib',env=dict(os.environ,BINDINGS=str(work/'shapes.rs')))
        lib.write_text(lib.read_text()+'\nextern crate shapes_bridge;\n')
    build=web/'build.rs'
    build.write_text((rust/'web/build.rs').read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}",env!("TMPDIR"));
    println!("cargo:rerun-if-changed={}/libshapes_bridge.rlib",env!("TMPDIR"));'''))
    install(web/'src',capture)
    return tree

def suites(work, capture, run, full=False):
    tree=prepare(work,capture,run)
    env=dict(os.environ, RUST_TEST_THREADS='2',NODE_OPTIONS='--require='+str(Path('../oracle/tempdir.cjs').resolve()))
    name='stock' if capture else 'adapter'
    if capture:
        trace=work/'trace.tsv'
        trace.write_text('')
        env['WEB_SHAPES_TRACE']=str(trace)
    cmd=['cargo','test','--offline','--locked','--no-fail-fast','--manifest-path',str(tree/'Cargo.toml'),'-p','exact-static-web']
    jobs=[['--lib','--','shapes::tests::','component_factories::tests::'],['--test','root-markup','--test','row-markup']]
    if full: jobs=[[],['-p','exact-web-routes-check']]
    results={}
    for i,job in enumerate(jobs):
        args=(cmd[:-2] if full and i else cmd)+job
        log=work/f'{name}{i}.log'
        print(' '.join(args),flush=True)
        with log.open('w') as f:
            rc=subprocess.run(args,env=env,stdout=f,stderr=subprocess.STDOUT).returncode
        data=log.read_text()
        counts=Counter()
        for part in re.split(r'(?m)(?=^ +(?:Running [^\n]+\.rs \(|Doc-tests ))',data)[1:]:
            hits=re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',part)
            if hits:
                p,b,j=map(int,hits[-1])
                counts.update(passed=p,failed=b,ignored=j)
        results[str(i)]=dict(counts,exit=rc,cmd=' '.join(args).replace(str(work),'$TMPDIR'))
        print(results[str(i)],flush=True)
        if rc or not counts['passed']:
            print(data[-2200:],flush=True)
    return results

def harvest(work):
    lines=(work/'trace.tsv').read_text().splitlines()
    keys=Counter()
    rows=set()
    for line in lines:
        case,vec=line.split('\t',1)
        keys[case]+=1
        rows.add(vec)
    print('observed',len(lines),'distinct',len(rows),flush=True)
    return ''.join(s+'\n' for s in sorted(rows)),keys

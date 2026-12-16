from pathlib import Path
import os
import shutil
import subprocess
import re


def install(work, rust, root):
    tree = work/'workspace'
    src = tree/'apple/tool/src'
    original = rust/'apple/tool/src'
    def shim(name):
        return (root/'oracle/adapter'/f'{name}.rs').read_text()
    rec = (original/'recorded_canvas.rs').read_text()
    (src/'recorded_canvas.rs').write_text(rec[rec.index('#[allow'):rec.index('/// Refuse')]
                                          +shim('commands')+shim('plan'))
    build = (original/'build/canvas.rs').read_text()
    for marker, name in [('impl CanvasProduct {','product'),('impl Configuration {','configuration'),
                         ('pub(super) fn prepare(', 'prepare'), ('fn cargo_args(','args'), ('fn write_shim(', 'shim'),
                         ('#[cfg(all(test, target_os = "macos"))]\nimpl Options {','archive_build'), ('#[doc(hidden)]\npub fn typecheck_caltrain_canvas_inputs(', 'typecheck'), ('fn product_archive(','archive'),
                         ('pub(super) fn header()', 'header')]:
        a = build.index(marker)
        # write_shim contains a raw Rust template with braces at column zero.
        b = build.index('\nfn cargo_args(',a) if name=='shim' else build.index('\n}',a)+2
        build = build[:a]+shim(name)+build[b:]
    views=(root.parent/'selection/oracle/adapter/views.rs').read_text().split('// cp_ancestor_nodes')[0]
    build+='\nmod canvas_views {\n'+views+'}\n'
    (src/'build/canvas.rs').write_text(build)
    shutil.copy(work/'abi/canvas.rs',src/'canvas_abi.rs')
    (src/'lib.rs').write_text((original/'lib.rs').read_text()+'\ninclude!("canvas_abi.rs");\n')
    script = tree/'apple/tool/build.rs'
    assert not (original.parent/'build.rs').exists()
    script.write_text('''fn main() {
    println!("cargo:rerun-if-env-changed=CANVAS_ARCHIVE");
    let path = std::env::var("CANVAS_ARCHIVE").unwrap();
    println!("cargo:rerun-if-changed={path}/libcanvas.a");
    println!("cargo:rustc-link-search=native={path}");
    println!("cargo:rustc-link-lib=static=canvas");
}
''')
    return tree


def suite(work, rust, root):
    tree = install(work,rust,root)
    results=[]
    cases=[('exact-apple-tool',['--lib','build::canvas::tests']),
           ('exact-apple-tool',['--test','canvas_2d','--test','canvas_registry']),
           ('exact-session-ios',['--test','resident_canvas']),
           ('exact-session-ios',['--lib'])]
    if os.uname().sysname=='Darwin':
        cases.append(('exact-macos',['--no-fail-fast']))
    cases.append(('exact-apple-tool',[]))
    for package, options in cases:
        args=['cargo','test','--offline','--locked','-p',package,*options,'--','--test-threads=2']
        print('Running',*args,flush=True)
        path=work/f'linked-{len(results)}.log'
        env=dict(os.environ,CANVAS_ARCHIVE=str(work),CARGO_TARGET_DIR=str(work/'linked'))
        # Select Xcode for the tool's SDK probes without changing xcode-select.
        if package=='exact-apple-tool' and os.environ.get('CANVAS_XCODE'):
            env['CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER']='env DEVELOPER_DIR='+os.environ['CANVAS_XCODE']
        with path.open('w') as f:
            p=subprocess.run(args,cwd=tree,env=env,
                             stdout=f,stderr=subprocess.STDOUT)
        log=path.read_text()
        totals=re.findall(r'test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored',log)
        row=dict(command=' '.join(args),exit=p.returncode,
                 suites=[dict(passed=int(a),failed=int(b),ignored=int(c)) for a,b,c in totals])
        if p.returncode or not totals:
            row['diagnostics']=[line[:600].replace(str(work.parent),'$CARGO_TARGET_DIR') for line in
                                log.splitlines() if 'panicked at' in line or 'called `Result::unwrap()`' in line
                                or '... FAILED' in line or line.startswith('error[')][:50]
            row['failure']=log[-2600:].replace(str(work.parent),'$CARGO_TARGET_DIR')
        print(row,flush=True)
        results.append(row)
        (work/'integration-progress.json').write_text(__import__('json').dumps(results,indent=2))
        if not totals and 'could not compile `exact-apple-tool`' in log:
            break
    return results

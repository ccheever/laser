"""Keep the reference tree read-only. Change only implementation bodies in scratch."""
from . import calls, scene, probes
import os, re, shutil, subprocess
from pathlib import Path


def overlay(rust, scratch, abi):
    root = scratch/'stock'
    if not root.exists():
        shutil.copytree(rust, root, symlinks=True, ignore=shutil.ignore_patterns('.git','target','.lake'))
    package = root/'engine/core-engine'
    bindings = package/'fields-bindings'
    bindings.mkdir(exist_ok=True)
    (bindings/'Cargo.toml').write_text("""[package]
name = "fields-bindings"
version = "0.1.0"
edition = "2021"
[lib]
path = "lib.rs"
""")
    (bindings/'lib.rs').write_text('include!("fields.rs");\n')
    (bindings/'fields.rs').write_text(probes.traced_bindings((abi/'fields.rs').read_text()))
    (bindings/'build.rs').write_text("""
fn main() {
    println!("cargo:rustc-link-search=native={}", env!("FIELDS_ABI"));
    println!("cargo:rustc-link-lib=static=fields");
}
""")
    os.environ['FIELDS_ABI']=str(abi)
    manifest=package/'Cargo.toml'
    original = (rust/'engine/core-engine/Cargo.toml').read_text()
    manifest.write_text(original.replace('[dependencies]', '[dependencies]\nfields-bindings = { path = "fields-bindings" }'))
    lock=(rust/'Cargo.lock').read_text()
    pos=lock.index('dependencies = [',lock.index('name = "exact-core-engine"'))+len('dependencies = [')
    (root/'Cargo.lock').write_text(lock[:pos]+'\n "fields-bindings",'+lock[pos:]+
        '\n[[package]]\nname = "fields-bindings"\nversion = "0.1.0"\n')
    source=rust/'engine/core-engine/src'
    code=(source/'carried.rs').read_text()
    a=code.index('fn video_flags(')
    b=code.index('\n}',a)+2
    code=code[:code.index('{',a)]+'''{
    fields_bindings::ce_fields_video_flags(video_columns(set), bundled).unwrap()
}
#[cfg(any(test, exact_native))]
'''+Path('oracle/adapter/video.rs').read_text()+code[b:]
    (package/'src/carried.rs').write_text(scene.install(calls.carried(code),calls.body,scratch))
    helpers=(source/'publication_helpers.rs').read_text()
    (package/'src/publication_helpers.rs').write_text(calls.publication(helpers)+probes.test_module(source))
    sites=(source/'sites.rs').read_text()
    (package/'src/sites.rs').write_text(Path('oracle/adapter/sites.rs').read_text()+'\n'+Path('oracle/adapter/wide.rs').read_text()+'\n'+sites[sites.index('#[cfg(test)]'):])
    return root


def restore(rust, scratch):
    root=scratch/'stock'
    if not root.exists():
        shutil.copytree(rust, root, symlinks=True, ignore=shutil.ignore_patterns('.git','target','.lake'))
    for path in ['Cargo.lock','engine/core-engine/Cargo.toml','engine/core-engine/src/carried.rs',
                 'engine/core-engine/src/sites.rs','engine/core-engine/src/publication_helpers.rs']:
        shutil.copy2(rust/path,root/path)
    bindings=root/'engine/core-engine/fields-bindings'
    if bindings.exists(): shutil.rmtree(bindings)
    return root


def integrated(rust, scratch, abi):
    root=restore(rust,scratch)
    report={}
    # Run all other integration targets separately even when contract
    # fails to compile. Keep the original full crate command as the gate.
    others=[a for path in sorted((rust/'engine/core-engine/tests').glob('*.rs'))
            if path.stem!='contract' for a in ('--test',path.stem)]
    for label, tree, package, args in [
        ('stock',root,'exact-core-engine',['--test','contract']),
        ('worker',root,'exact-engine-worker',['--','--show-output']),
        ('library',root,'exact-core-engine',['--lib','--','--show-output']),
        ('engine',root,'exact-core-engine',[]),
        ('other_tests',root,'exact-core-engine',others)]:
        if label=='worker': overlay(rust,scratch,abi)
        cmd=['cargo','test','--offline','--locked','-p',package,*args]
        print(label,*cmd,flush=True)
        log=scratch/(label+'.log')
        with log.open('w') as f:
            result=subprocess.run(cmd,cwd=tree,stdout=f,stderr=subprocess.STDOUT)
        output=log.read_text()
        counts=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',output)
        report[label]=dict(command=' '.join(cmd),exit=result.returncode,
                           passed=sum(int(a) for a,b in counts),ignored=sum(int(b) for a,b in counts))
        if label=='worker':
            report[label]['adapters']=probes.coverage(root,rust/'engine/core-engine/src')
            if not result.returncode:
                report[label].update(probes.gate(output,probes.WORKER))
        if label=='library' and not result.returncode:
            report[label]['runtime']=probes.check(output,root)
            report[label]['probe_passed']=output.count('fields_adapter_probe ... ok')
            report[label]['navigation_probe_passed']=output.count('fields_navigation_probe ... ok')
            assert report[label]['navigation_probe_passed']==report[label]['probe_passed']==1
            report[label]['passed']-=report[label]['probe_passed']+report[label]['navigation_probe_passed']
        if result.returncode:
            begin=output.find('error[')
            error=output[begin:begin+1600] if begin>=0 else output[-1600:]
            report[label]['failure']=error.replace(str(tree),'$TREE').replace(str(scratch),'$TMPDIR')
        print(report[label],flush=True)
    remaining(report,rust,scratch)
    return report


def remaining(report,rust,scratch):
    # Cargo stops at the first failed integration target. Preserve its
    # original result and explicitly attempt every not-yet-run target.
    initial=report['other_tests']
    if not initial['exit']: return
    log=(scratch/'other_tests.log').read_text()
    seen=set(re.findall(r'Running tests/([^/ ]+)\.rs ',log))
    partly_run=re.findall(r'test result: FAILED\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
    initial['partial_targets']=[dict(passed=int(a),failed=int(b),ignored=int(c)) for a,b,c in partly_run]
    if 'failures:' in log:
        initial['failure']=log[log.index('failures:'):].replace(str(scratch),'$TMPDIR')
    args=[a for p in sorted((rust/'engine/core-engine/tests').glob('*.rs'))
          if p.stem!='contract' and p.stem not in seen for a in ('--test',p.stem)]
    if not args: return
    cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-core-engine',*args]
    print(*cmd,flush=True)
    with (scratch/'remaining.log').open('w') as out:
        rc=subprocess.run(cmd,cwd=scratch/'stock',stdout=out,stderr=subprocess.STDOUT).returncode
    data=(scratch/'remaining.log').read_text()
    counts=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',data)
    report['remaining']=dict(command=' '.join(cmd),exit=rc,passed=sum(int(a) for a,b,c in counts),
                             failed=sum(int(b) for a,b,c in counts),ignored=sum(int(c) for a,b,c in counts))
    if rc: report['remaining']['failure']=data[-3000:].replace(str(scratch),'$TMPDIR')
    print(report['remaining'],flush=True)

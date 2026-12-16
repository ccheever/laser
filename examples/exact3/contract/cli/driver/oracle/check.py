import json
import os
import platform
import re
import shlex
import shutil
import subprocess
import sys
from pathlib import Path
from stage import root, work, stage

oracle = root/'oracle'
rust = Path(os.environ['RUST_TREE']).resolve()
laser = os.environ['LASER']
rungs = {str(i): [] for i in range(1,4)}
pin = os.getenv('EXACT3_PIN') or (Path(os.environ['KPORT'])/'exact3-pin').read_text().strip()
evidence = dict(host=platform.platform(), compiler_pin=os.environ['K_PIN'], exact3_pin=pin,
                rustc=subprocess.check_output(['rustc','--version'], text=True).strip(), rungs=rungs)

def clean(s):
    for name, path in [('LASER',laser),('DRIVER',root),('RUST_TREE',rust),('WORK',work),('PYTHON',sys.executable)]:
        s = s.replace(str(path), '$'+name)
    return s

def run(rung, name, cmd, cwd=work):
    print(name)
    step = dict(command=clean(shlex.join(map(str,cmd))), cwd=clean(str(cwd)), name=name)
    rungs[str(rung)].append(step)
    p = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    (work/(name+'.log')).write_text(p.stdout)
    step['exit'] = p.returncode
    if p.returncode:
        step['output'] = clean(p.stdout[-3000:])
        raise RuntimeError(step['output'])
    if m := re.search(r'LEAN (\d+)/(\d+)', p.stdout):
        step.update(approved=int(m[1]), residual=int(m[2])-int(m[1]))
    return p.stdout

def rustc(name, link=False):
    libs = {}
    paths = set()
    for line in (work/'cargo.log').read_text().splitlines():
        if not line.startswith('{'): continue
        a=json.loads(line)
        for f in a.get('filenames',[]):
            if f.endswith(('.so','.dylib','.rlib')):
                paths.add(str(Path(f).parent))
                libs[a['target']['name']] = f
    args=['-Cpanic=abort','--edition=2024','-O',str(oracle/(name+'.rs')),'-o',name]
    for p in sorted(paths):
        args += ['-L','dependency='+p]
    for lib in ['contract','contract_syntax','contract_lower','exact_plan','exact_data_seam','contract_types','contract_analyze']:
        args += ['--extern',lib+'='+libs[lib]]
    if link:
        args += ['-L','native=.','-l','static=driver']
    (work/(name+'.args')).write_text('\n'.join(args)+'\n')
    run(2,'link_'+name,['rustc','@'+name+'.args'])

def fixture():
    it=rust/'contract/cli/tests/it'
    props=(it/'properties.rs').read_text()
    (work/'example.contract').write_text(props.split('r#"')[1].split('"#;')[0])
    lines=(it/'tests_decl.rs').read_text().splitlines()
    scripts=work/'scripts'
    if scripts.exists(): shutil.rmtree(scripts)
    scripts.mkdir()
    for i, line in enumerate(lines):
        if 'let src = "epoch ' in line or 'let src = "fail fetch ' in line:
            (scripts/str(i)).write_text(json.loads(line.split(' = ')[1][:-1]))
    (scripts/'method').write_text('test "input"\n  tap "increment"\n')
    src=(rust/'contract/cli/tests/it/forma_icons.rs').read_text()
    block=src.split('fn warnings_that_change_the_native_app_come_first')[1]
    view=json.loads(re.search(r'let view = (".*");',block)[1])
    calls=(rust/'contract/cli/tests/it/calls.rs').read_text().split('fn raw_snapshot_reads_remain_pinned')[1]
    (work/'swap.contract').write_text(json.loads(re.search(r'let src = (".*");',calls)[1]))
    d=work/'icons'
    d.mkdir(exist_ok=True)
    (d/'app.contract').write_text(view)
    (d/'app.json').write_text('{"app":{"id":"dev.test.icons","name":"Icons"},"host":{"ios":{},"web":{}}}')
    (d/'app.forma').write_text("forma t\n\ntheme\n  ink = #000000\n\nicons\n")

def replay(vectors,focus):
    from replay import tests
    blocks=tests(vectors)
    content = (work/'driver.lsrk').read_text()+'\n'+'\n'.join(blocks[n] for n in (focus or blocks))
    (work/'tests.lsrk').write_text(content)
    result=json.loads(run(2,'test',[laser,'test','tests.lsrk','--json','--native-timeout-ms','3600000']))
    entry,=result['entries']
    assert result['ok'] and entry['status']=='complete' and entry['path']=='tests.lsrk'
    assert result['passed']==len(entry['tests'])>0
    rungs['2'][-1].update(passed=result['passed'],vectors=len(vectors.splitlines()),arms=result['arms'])
    (work/'wasm_tests.lsrk').write_text(content.replace('pub fn test_cli_', '@export_abi\npub fn test_cli_'))
    run(2,'build_tests',[laser,'build','wasm_tests.lsrk','--release','--lean','--target=wasm32','-o','tests.wasm'])
    n=int(run(2,'wasm_tests',['node',oracle/'wasm.js']))
    assert result['passed']==n
    rungs['2'][-1]['passed']=n

def journal_oracle():
    # The public bake entry cannot inject arbitrary private journal lines.
    # Compile its original conditional unchanged with a one-line runner.
    source=(rust/'contract/cli/src/lib.rs').read_text()
    a=source.index('    if let Some(line) = runner.journal()',source.index('fn first_frame'))
    b=source.index('    lint(&mut runner',a)
    (work/'journal.rs').write_text("""
use contract::BakeError;
struct Runner<'a>(&'a str);
impl<'a> Runner<'a> {
    fn journal(&self)->std::iter::Once<&'a str> { std::iter::once(self.0) }
}
pub fn check(line:&str)->Result<(),BakeError> {
    let runner=Runner(line);
"""+source[a:b]+"""
    Ok(())
}
""")

def main():
    focus=sys.argv[2:] if sys.argv[1:2]==['focus'] else []
    if not focus and sys.argv[1:] not in ([],['bench'],['replay']): raise SystemExit('usage: ./check.sh [bench|replay|focus MODULE ...]')
    stage()
    run(1,'native',[laser,'build','driver.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libdriver.a'])
    abi=(work/'abi/driver.rs').read_text()
    revision=re.search(r'laserc \(git ([0-9a-f]+)\)',abi)[1]
    assert evidence['compiler_pin'].startswith(revision)
    evidence['compiler_build']=revision
    run(1,'wasm',[laser,'build','driver.lsrk','--release','--lean','--target=wasm32','-o','driver.wasm'])
    run(2,'cargo',['cargo','build','--offline','--locked','--release','-p','contract','--lib','--message-format=json'],rust)
    if sys.argv[1:]==['bench']:
        import resource
        rustc('bench',True)
        proc=subprocess.Popen(['./bench'],cwd=work)
        _,status,usage=os.wait4(proc.pid,0)
        proc.returncode=os.waitstatus_to_exitcode(status)
        assert proc.returncode==0
        print("paired process maxrss",usage.ru_maxrss,platform.system())
        return
    fixture()
    rustc('harvest')
    vectors=run(2,'harvest',['./harvest'])
    assert vectors==(oracle/'vectors.tsv').read_text(), 'Rust vectors changed'
    replay(vectors,focus)
    journal_oracle()
    rustc('generated',True)
    n=int(run(2,'generated',['./generated',*(['1000'] if focus else [])]))
    assert n==(1000 if focus else 1_000_000)
    if focus: return
    rungs['2'][-1]['cases']=n
    from audit import audit
    rungs['2'].extend(audit(vectors))
    if len(sys.argv)==1:
        from integration import integration
        integration(rungs['3'],run)

if __name__=='__main__':
    try:
        main()
    finally:
        if len(sys.argv)==1: (root/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

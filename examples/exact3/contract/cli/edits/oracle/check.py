import json, os, re, shutil, sys
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'oracle'))
from group_runner import (audit, evidence, finish, laser, oracle, repo, run, rust,
                          rustc, work, wasm_replay, target)

def lit(b):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else f'\\x{c:02x}' for c in b)+'"'

def answers(module, deps=()):
    shutil.copyfile(oracle/(module+'.rs'),work/(module+'.rs'))
    rustc(module,module+'_vectors',deps=deps)
    rows=run(2,module+'_answers',['./'+module+'_vectors'])
    assert rows and rows==(oracle/(module+'.tsv')).read_text(), 'changed Rust vectors for '+module
    evidence['rungs']['2'][-1]['cases']=len(rows.splitlines())
    return [line.split('\t') for line in rows.splitlines()]

def spans():
    rows=answers('span',('contract_syntax',))
    tests=['from "span.lsrk" import cli_span_byte_range']
    for i,(src,l,c,e,status,a,b) in enumerate(rows):
        if i%14==0:
            tests += [f'pub fn test_cli_span_{i}() -> bool:', '  var pair: FixedArray[u32,2]=fixed_new()']
        tests += [f'  if cli_span_byte_range(src: {lit(bytes.fromhex(src))}, line: {l}, col: {c}, end_col: {e}, edit pair: pair.as_mut_slice())!={status}: return false']
        if status=='1':
            tests += [f'  if pair[0]!={a} or pair[1]!={b}: return false']
        if i%14==13 or i+1==len(rows): tests.append('  return true')
    tests += ['''pub fn test_cli_span_refusal() -> bool:
  var pair: FixedArray[u32,2]=fixed_new()
  var short: FixedArray[u32,1]=fixed_new()
  if cli_span_byte_range(src: b"\\xff", line: 1, col: 1, end_col: 2, edit pair: pair.as_mut_slice())!=-2: return false
  return cli_span_byte_range(src: b"", line: 1, col: 1, end_col: 1, edit pair: short.as_mut_slice())==-1''']
    return tests

def stage():
    base=repo.parents[2]/'base/snapshot'
    latest=max(p for p in base.iterdir() if p.name.isdigit())
    for path in (repo/'vendor/base').glob('*.lsrk'):
        assert path.read_bytes()==(latest/path.name).read_bytes()
        print(path.name,latest.name)
        shutil.copyfile(path,work/path.name)
    evidence['base']=latest.name
    for path in [repo.parent/'shared.lsrk', *repo.glob('*.lsrk')]:
        shutil.copyfile(path,work/path.name)

def sweep(name):
    # Restrict reuse to this module's entire transitive input set, including
    # the compiler. Workspaces shared with other CLI groups can be upgraded.
    import samples, hashlib
    cached=work/(name+'-audit.json')
    if cached.exists():
        prior=json.loads(cached.read_text())
        if prior.get('compiler_pin')!=evidence['compiler_pin']:
            cached.unlink()
    original=samples.inputs
    def inputs(mod,directory,path,command,**kwargs):
        files=[oracle/(name+'.tsv'),oracle/(name+'.rs'),Path(samples.__file__)]
        h=hashlib.sha256(evidence['compiler_pin'].encode())
        for file in files:
            h.update(file.read_bytes())
        return original(mod,directory,path/name,command+h.hexdigest(),imports=True)
    import fast,functools
    sample=samples.sample
    samples.sample=functools.partial(fast.sample,sample)
    samples.inputs=inputs
    try:
        audit(name)
    finally:
        samples.inputs=original
        samples.sample=sample

def main():
    assert sys.argv[1:] in ([],["bench"],["--group"])
    stage()
    import scan,legacy,batch,style,migration,location
    scan.stage(repo,work)
    css=(rust/'contract/cli/src/migrate_styles/css.rs').read_text()
    (work/'original_css.rs').write_text(css.split('\n',1)[1])
    migration.prepare(rust,work)
    migration.prepare_order(rust,work)
    location.prepare(rust,work)
    import report,sibling,editor
    editor.prepare(repo,work,rust)
    sibling.prepare(repo,work,rust)
    report.prepare(repo,work,rust)
    evidence['rustc_version']=run(2,'rustc',['rustc','--version'],cwd=rust).strip()
    assert evidence['rustc_version'].split()[1]==re.search(r'channel = "([^"]+)"',(rust/'rust-toolchain.toml').read_text())[1]
    assert evidence['compiler_pin'] in run(1,'pin',[laser,'--version'])
    run(2,'cargo',['cargo','build','--offline','--locked','--release','-p','contract','--lib','--bin','contract','--message-format=json'],cwd=rust)
    import replay,command,fixes,machine,wire
    modules={'span':spans,'formatting':lambda:replay.formatting(answers,lit),'migrate':lambda:command.tests(answers,lit),'slate':lambda:legacy.tests(answers,lit),'replacements':lambda:batch.tests(answers,lit)}
    modules.update(css_tokens=lambda:style.tokens(answers,lit),css=lambda:style.css(answers,lit),styles=lambda:migration.tests(answers,lit),order=lambda:migration.order(answers,lit))
    modules.update(calls=lambda:fixes.tests(answers,lit,"calls"),renames=lambda:fixes.tests(answers,lit,"renames"))
    modules["suggest"]=lambda:fixes.tests(answers,lit,"suggest")
    modules["wire"]=lambda:wire.tests(answers,lit)
    modules["location"]=lambda:location.tests(answers,lit)
    modules["machine"]=lambda:machine.tests(answers,lit)
    modules["sibling"]=lambda:sibling.tests(answers,lit)
    modules["report"]=lambda:report.tests(answers,lit)
    modules["editor"]=lambda:editor.tests(answers,lit)
    if sys.argv[1:]==['bench']: modules={'span':spans}
    for name,generate in modules.items():
        run(1,'verify_'+name,[laser,'verify',name+'.lsrk','--lean'])
        run(1,'build_'+name,[laser,'build',name+'.lsrk','--release','--lean','--emit-abi','abi','--static-lib','lib'+name+'.a'])
        body='\n'.join(generate())+'\n'
        path=name+'_test.lsrk'
        (work/path).write_text(body)
        result=json.loads(run(2,'test_'+name,[laser,'test',path,'--json']))
        assert result['ok'] and result['entry_errors']==result['failed']==result['fuel_exhausted']==0
        assert result['arms']==['native-o3','native-asan-ubsan','pilot']
        entry,=result['entries']
        assert entry['path']==path and entry['status']=='complete'
        assert [t['name'] for t in entry['tests'] if t['status']=='passed']==re.findall(r'^pub fn (test_cli_\w+)\(',body,re.M)
        evidence['rungs']['2'][-1].update(tests=len(entry['tests']),passed=result['passed'])
        assert evidence['rungs']['2'][-1]['passed']==body.count('pub fn test_cli_')>0
        wasm_replay(name+'_wasm',[name])
    if sys.argv[1:]==['bench']:
        import resource
        for name in ('bench.rs','span.tsv'):
            shutil.copyfile(oracle/name,work/name)
        rustc('bench','bench','-L','native=.','-l','static=span',deps=('contract_syntax',))
        import subprocess
        result=subprocess.Popen(['./bench'],cwd=work,stdout=subprocess.PIPE)
        _,status,usage=os.wait4(result.pid,0)
        result.returncode=os.waitstatus_to_exitcode(status)
        assert result.returncode==0
        print('pair,rust_ns,k_ns,checksum')
        print(result.stdout.read().decode(),end='')
        print('peak_rss_bytes',usage.ru_maxrss*(1 if sys.platform=='darwin' else 1024))
    else:
        import generate
        from adapter import suite
        suite.link(modules)
        generate.check()
        report.generated()
        sibling.generated()
        editor.generated()
        for name in modules: sweep(name)
        if not sys.argv[1:]: suite.compare(modules)

if __name__=='__main__':
    if sys.argv[1:]==['bench']: main()
    else: finish(main)

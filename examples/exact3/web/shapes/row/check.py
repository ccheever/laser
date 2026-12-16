"""Differential and module checks for the exact-plan value consumer."""
from pathlib import Path
import json
import os
import re
import shutil
import subprocess
import sys
from test_report import checked

here=Path(__file__).resolve().parent
dest=Path(os.environ['TMPDIR'])/'projection'
laser=os.environ['LASER']


def run(*cmd, reject=False, cwd=dest):
    result=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    if bool(result.returncode)!=reject:
        print(result.stdout[-2000:])
        raise RuntimeError(str(cmd[0])+' unexpected status '+str(result.returncode))
    return result.stdout


def literal(data):
    return 'b"'+''.join('\\x%02x'%i for i in data)+'"'


def replay():
    src=dest/'project_test.lsrk'
    tests=[(here/'project.lsrk').read_text(), (here/'private.lsrk').read_text()]
    for i,line in enumerate((here/'cases.tsv').read_text().splitlines()):
        paths,raw,want,size=line.split('\t')
        assert len(bytes.fromhex(want))==int(size)
        words=paths.split(',')
        setup=''.join(f'\ta[{j}]={word}\n' for j,word in enumerate(words))
        tests.append(f"""pub fn test_projection_{i}() -> bool:
	facets fuel
	var a: FixedArray[u32,{len(words)}]=fixed_new()
{setup}	return web_shapes_compare(paths: a.as_slice(), data: {literal(bytes.fromhex(raw))}, want: {literal(bytes.fromhex(want))})
""")
    src.write_text('\n'.join(tests))
    report=checked(json.loads(run(laser,'test',src,'--json','--native-timeout-ms','3600000','--pilot-fuel','200000000')),src)
    assert report['ok']
    return report


def rust_flags(*profile):
    rust=Path(os.environ['RUST_TREE'])
    source=(rust/'web/src/markup-row.rs').read_text()
    i=source.index("fn field<'a>")
    (dest/'field.rs').write_text(source[i:source.index('impl Bake {',i)])
    # Resolve hashed library paths via Cargo. Support both deps/ and per-crate out/.
    log=run('cargo','build',*profile,'--offline','--locked','--manifest-path',rust/'Cargo.toml',
            '-p','exact-plan','-p','exact-data-seam','--message-format=json')
    libs={}
    dirs=set()
    for line in log.splitlines():
        if not line.startswith('{'):continue
        msg=json.loads(line)
        if msg['reason']!='compiler-artifact':continue
        for file in msg['filenames']:
            if file.endswith(('.rlib','.dylib','.so')):
                dirs.add(Path(file).parent)
                libs[msg['target']['name']]=file
    flags=['-Ldependency='+str(d) for d in sorted(dirs)]
    for name in ['exact_plan','exact_data_seam']:
        flags+=['--extern',name+'='+libs[name]]
    return flags


def differential():
    flags=rust_flags()
    for fault in [False,True]:
        call=(here/'call.rs').read_text()
        if fault:
            call=call.replace('let mut out =','return Vec::new(); let mut out =',1)
        unit='mod k {include!("project.rs");}\n'+call+'\n'+(here/'cases.rs').read_text()
        (dest/'test.rs').write_text(unit)
        run('rustc','--edition=2021','-O','test.rs','-L.','-lstatic=project',*flags,'-o','test')
        output=run(dest/'test','192' if fault else '1000000',reject=fault)
        if fault:
            assert 'assertion' in output and 'case 1' in output
        else:
            assert output==(here/'cases.tsv').read_text()


def baseline():
    from bench import benchmark
    flags=rust_flags('--release')
    unit='mod k {include!("project.rs");}\n'+(here/'call.rs').read_text()
    unit+=(here/'cases.rs').read_text().split('fn fixture(')[0]+(here/'bench.rs').read_text()
    (dest/'bench.rs').write_text(unit)
    run('rustc','--edition=2021','-O','-Cpanic=abort','bench.rs','-L.','-lstatic=project',*flags,'-o','bench')
    pins=dict(compiler_pin=os.environ['K_PIN'],rust_pin=os.environ['EXACT3_PIN'],rustc=run('rustc','--version').strip())
    os.environ.pop('SHAPES_DECODE',None)
    benchmark(dest/'bench',pins,'row/typed400')
    os.environ['SHAPES_DECODE']='1'
    benchmark(dest/'bench',pins,'row/encoded400')


def main():
    dest.mkdir(exist_ok=True,parents=True)
    for name in ['records','values']:
        shutil.copy(Path('../../plan/shared')/(name+'.lsrk'),dest)
    for name in ['project.lsrk','cases.tsv','project.mjs']:
        shutil.copy(here/name,dest)
    if 'project-bench' in sys.argv:
        run(laser,'build','project.lsrk','--release','--lean','--static-lib','libproject.a','--emit-abi','.')
        baseline()
        return
    result=dict(compiler=os.environ['K_PIN'],tests=replay())
    if 'replay' in sys.argv:
        print(result)
        return
    for target in ['native64','wasm32']:
        flags=['--static-lib','libproject.a','--emit-abi','.'] if target=='native64' else ['--target=wasm32','-o','project.wasm']
        log=run(laser,'build','project.lsrk','--release','--lean',*flags)
        approved,total=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
        result[target]=dict(approved=approved,residual=total-approved)
    result['wasm_vectors']=int(run('node','project.mjs','project.wasm'))
    differential()
    result.update(differential=1000000,bypass_refused=True)
    fault=(here/'project.lsrk').read_text().replace('return as_i64(dst.len)','return 0')
    (dest/'fault.lsrk').write_text(fault)
    run(laser,'build','fault.lsrk','--release','--lean','--target=wasm32','-o','fault.wasm')
    assert 'AssertionError' in run('node','project.mjs','fault.wasm',reject=True)
    result['answer_fault_refused']=True
    from sample import audit
    result['audit']=audit(here,dest)
    (here/'evidence.json').write_text(json.dumps(result,indent=2)+'\n')
    print(result,flush=True)


if __name__=='__main__':
    main()

"""Rebuild from pinned tests and stage each K root as a sibling of the schema."""
from pathlib import Path
import json
import os
import re
import shutil
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[2]/'oracle'))
from group_runner import (evidence, finish, laser, oracle, repo, run,
                          rust, wasm_replay, work)

from stages import stage, modules
from audits import audit
from reference import vectors, generate_native


def boundaries():
    src = (rust/'contract/cli/src/termination.rs').read_text()
    limit = (rust/'contract/lower/src/termination.rs').read_text()
    (work/'summary.rs').write_text(re.search(r'pub const LIST_STEP_LIMIT:.*',limit)[0]+'\n'+
                                   src[src.index('fn summarize('):src.index('fn warnings(')])
    shutil.copyfile(oracle/'edges.rs',work/'edges.rs')
    run(2,'compile_edges',['rustc','--edition=2024','edges.rs'])
    rows = run(2,'edges',['./edges'])
    assert rows and rows==(oracle/'edges.tsv').read_text()
    evidence['rungs']['2'][-1]['cases']=len(rows.splitlines())
    return rows


def oracle_arguments():
    src = (rust/'contract/cli/tests/termination_coverage.rs').read_text()
    helpers = src[src.index('const STATE'):src.index('fn warnings')]
    cases = src[src.index('    let cases ='):src.index('    let mut failures')]
    (work/'cases.rs').write_text(helpers+'fn programs() -> Vec<String> {\n'+cases+'''
    cases.into_iter().flat_map(|(_,s,_)| [with_maximum(&s,false),with_maximum(&s,true)]).collect()
}
''')
    source=(rust/'contract/cli/tests/collection_checks.rs').read_text()
    with (work/'cases.rs').open('a') as stream:
        stream.write(source[source.index('const NOTES:'):source.index('/// An app directory')])
    advice=(rust/'contract/cli/src/build_advice.rs').read_text()
    cases=advice.split('for source in [',1)[1].split('] {',1)[0]
    with (work/'cases.rs').open('a') as stream:
        stream.write('fn advice_cases() -> Vec<&\'static str> {vec!['+cases+']}\n')
    for f in oracle.glob('*.rs'):
        shutil.copyfile(f,work/f.name)
    output = run(2,'cargo',['cargo','test','--offline','--locked','-p','contract',
                            '--test','termination_coverage','--no-run','--message-format=json'],cwd=rust)
    products = [json.loads(line) for line in output.splitlines() if line.startswith('{')]
    files = [Path(p) for m in products for p in m.get('filenames',[])
             if p.endswith(('.rlib','.so','.dylib'))]
    args = ['--edition=2024','harvest.rs','-o','harvest']
    for name in ['contract','exact_plan','contract_lower']:
        lib = next(p for p in files if p.name.split('-')[0]=='lib'+name or p.name=='lib'+name+'.rlib')
        args += ['--extern',name+'='+str(lib)]
    for directory in sorted({p.parent for p in files}):
        args += ['-Ldependency='+str(directory)]
    (work/'harvest.args').write_text('\n'.join(args)+'\n')
    return args


def compile_oracle():
    oracle_arguments()
    run(2,'compile_oracle',['rustc','@harvest.args'])
    rows = run(2,'answers',['./harvest'])
    assert rows and rows==(oracle/'termination.tsv').read_text()
    evidence['rungs']['2'][-1]['cases']=len(rows.splitlines())
    result=run(2,'collection_vectors',['./harvest','collection'])
    assert result==(oracle/'collection/cases.tsv').read_text()
    plain,diagnostic,collection=result.splitlines()
    assert plain=='0\t0' and collection=='1\t1'
    evidence['rungs']['2'][-1]['cases']=3
    text=diagnostic.replace('\t',r'\x00')
    with (work/'collection_test.lsrk').open('a') as stream:
        stream.write(f'''
pub fn test_cli_collection_refusal() -> bool:
    let expected=b"{text}"
    var data: FixedArray[u8,128]=fixed_new()
    if cli_collection_error(edit dst: data.as_mut_slice().take_mut(expected.len-1))!=-1: return false
    if cli_collection_error(edit dst: data.as_mut_slice().take_mut(expected.len))!=as_i64(expected.len): return false
    return data.as_slice().eq_at(0,expected)
'''.replace('    ','\t'))
    advice=run(2,'advice_vectors',['./harvest','advice'])
    assert advice==(oracle/'build_advice/cases.tsv').read_text()
    evidence['rungs']['2'][-1]['cases']=len(advice.splitlines())
    with (work/'build_advice_test.lsrk').open('a') as stream:
        for line in advice.splitlines():
            i,errors,surfaces,clocks,ranks,ids=map(json.loads,line.split('\t'))
            data=''.join(r'\x%02x'%n for n in ranks)
            conditions=['result[0]=='+str(errors),'result[1]=='+str(surfaces%2**32),'result[2]=='+str(clocks)]
            conditions.extend(f'ids[{j}]=={v}' for j,v in enumerate(ids))
            stream.write(f'''
pub fn test_cli_advice_result_{i}() -> bool:
    var ids: FixedArray[u32,{max(1,len(ids))}]=fixed_new()
    var result: FixedArray[u32,3]=fixed_new()
    if cli_advice_publish(compiled: {errors},surfaces: {surfaces%2**32},clocks: {clocks},syntax: false,ranks: b"{data}",edit ids: ids.as_mut_slice(),edit result: result.as_mut_slice())!=0: return false
    return {' and '.join(conditions)}
'''.replace('    ','\t'))
    digest=run(2,'paging_vector',['./harvest','paging']).strip()
    assert digest==(oracle/'lowered/paging.tsv').read_text().strip()
    data=''.join(r'\x%02x'%b for b in int(digest).to_bytes(8,'little'))
    with (work/'lowered_test.lsrk').open('a') as stream:
        stream.write(f'\npub fn test_cli_original_digest() -> bool:\n\treturn cli_analysis_envelope(account: false,changed: true,original: b"frme{data}",digest: {digest})==2\n')
    evidence['rungs']['2'][-1]['cases']=1
    return rows


def summary_tests(rows):
    tests=[]
    for row in rows.splitlines():
        i,bits,steps,instances,maxima,loops,fields=map(json.loads,row.split('\t'))
        tests.append(f'pub fn test_cli_summary_{i}() -> bool:')
        for name,typ,values in [('f','u8',bits),('s','u64',steps),('r','u64',instances),('m','u32',maxima)]:
            tests.append(f'\tvar {name}: FixedArray[{typ},{max(1,len(values))}]=fixed_new()')
            for j,v in enumerate(values):
                tests.append(f'\t{name}[{j}]={v}')
        tests.append('\tvar cells: FixedArray[u64,8]=fixed_new()')
        tests.append(f'\tif not cli_termination_summary(flags: f.as_slice().take({len(bits)}),steps: s.as_slice().take({len(steps)}),instances: r.as_slice().take({len(instances)}),maxima: m.as_slice().take({len(maxima)}),loops: {loops},coverage: 17,warnings: 21,edit cells: cells.as_mut_slice()): return false')
        tests.append('\treturn '+' and '.join(f'cells[{j}]=={v}' for j,v in enumerate(fields)))
    with (work/'termination_test.lsrk').open('a') as out:
        out.write('\n'+'\n'.join(tests)+'\n')


def main():
    evidence['compiler']=run(1,'compiler',[laser,'--version']).strip()
    assert 'git='+evidence['compiler_pin'] in evidence['compiler']
    evidence['rustc_version']=run(2,'rustc',['rustc','--version'],cwd=rust).strip()
    assert evidence['rustc_version'].split()[1] in (rust/'rust-toolchain.toml').read_text()
    for path in [repo.parent/'shared/shared.lsrk',repo.parent/'shared/compile_call.lsrk',repo.parent/'shared/diagnostics.lsrk',*repo.glob('*.lsrk')]:
        shutil.copyfile(path,work/path.name)
    stage()
    summary_tests(boundaries()+compile_oracle())
    vectors()
    import orders
    orders.replay()
    for m in modules:
        report=run(1,'build_'+m,[laser,'build',m+'.lsrk','--release','--lean','--emit-abi','abi',
                           '--static-lib','lib'+m+'.a'])
        if counts:=re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean',report):
            evidence['rungs']['1'][-1].update(approved=int(counts[1]),residual=int(counts[2])-int(counts[1]))
        root=m+'_test.lsrk'
        result=run(2,'test_'+m,[laser,'test',root,'--json'])
        data=json.loads(result)
        assert data['ok'] and [item['path'] for item in data['entries']]==[root]
        assert all(item['status']=='complete' for item in data['entries'])
        evidence['rungs']['2'][-1].update(tests=len(data['entries'][0]['tests']),passed=data['passed'])
        assert evidence['rungs']['2'][-1]['passed']==(work/root).read_text().count('pub fn test_cli_')>0
    wasm_replay('analysis_replay',modules)
    shutil.copyfile(oracle/'extent.c',work/'extent.c')
    run(2,'build_extent',['cc','-O3','-ffp-contract=off','-Iabi','extent.c','libplacement.a','-o','extent_probe'])
    run(2,'extent',['./extent_probe'])
    evidence['rungs']['2'][-1]['cases']=2
    for m in modules:
        audit(m)
    if sys.argv[1:]!=['--differential']:
        from integration import integrate, controls, gate
        integrate(modules)
        controls()
        generate_native()
        from consumer import consumers
        consumers()
        gate()


def bench(joined):
    import subprocess
    shutil.copyfile(repo.parent/'shared/shared.lsrk',work/'shared.lsrk')
    for p in [repo/'termination.lsrk',oracle/'bench.rs']:
        shutil.copyfile(p,work/p.name)
    run(1,'build_bench',[laser,'build','termination.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libtermination.a'])
    if joined:
        boundaries()
        args=oracle_arguments()
        shutil.copyfile(oracle/'adapter/summary.rs',work/'adapted_summary.rs')
        run(1,'joined_bench',['rustc','--edition=2024','-O','joined.rs','-Lnative=.','-lstatic=termination',*args[4:]])
        subprocess.run(['./joined'],cwd=work,check=True)
        return
    run(1,'rust_bench',['rustc','--edition=2024','-O','bench.rs','-Lnative=.','-lstatic=termination'])
    subprocess.run(['./bench'],cwd=work,check=True)


if sys.argv[1:] in (['bench'],['bench-joined']):
    bench(sys.argv[1]=='bench-joined')
else:
    finish(main)

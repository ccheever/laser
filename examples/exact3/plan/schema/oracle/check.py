"""Build in scratch. The Rust checkout and shared declarations stay read-only."""
import csv
import gzip
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess
import sys
import tempfile

env = os.environ
emit_only = sys.argv[1:]==['emit']
rust = None if emit_only else Path(env['RUST_TREE']).resolve()
src = Path.cwd()
scratch=Path(env['TMPDIR'] if 'TMPDIR' in env else env.get('CARGO_TARGET_DIR',env['LASER_CACHE_DIR'])).resolve()
scratch.mkdir(parents=True,exist_ok=True)
work = Path(tempfile.mkdtemp(prefix='schema-', dir=scratch))
laser = env['LASER']
print(work, flush=True)
report = dict(host=platform.platform(), commands=[], files={}, ok=False)
def run(rung, *args, cwd=work, reject=False):
    cmd = shlex.join(list(map(str, args)))
    for path, name in [(work, '$WORK'), (src, '$SRC'), (rust,'$RUST_TREE'), (env.get('CARGO_TARGET_DIR'),'$CARGO_TARGET_DIR'), (laser, '$LASER')]:
        if not path: continue
        cmd = cmd.replace(str(path), name)
    if str(args[0]).endswith('/rustc'):
        cmd = cmd.replace(str(args[0]),'$RUSTC')
    entry = dict(rung=rung, command=cmd, cwd=str(cwd).replace(str(work),'$WORK').replace(str(rust),'$RUST_TREE'))
    report['commands'].append(entry)
    print(cmd[:160], flush=True)
    p = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    entry['exit'] = p.returncode
    if bool(p.returncode) != reject:
        (work/'failure.log').write_text(p.stdout)
        entry['failure'] = p.stdout[-2000:]
        raise RuntimeError(entry['failure'])
    if '--json' in args:
        info = json.loads(p.stdout)
        if 'passed' in info:
            assert set(info['arms']) == {'native-o3','native-asan-ubsan','pilot'}
            assert bool(info['failed']) == reject
            assert info['test_report_version']==2 and info['entry_errors']==0
            assert info['ok']==(not reject) and len(info['entries'])==1
            item=info['entries'][0]
            assert item['path']==args[2] and item['status']=='complete' and not item['error']
            statuses=[t['status'] for t in item['tests']]
            assert statuses and set(statuses)<={'passed','failed'} and not info['fuel_exhausted']
            assert statuses.count('passed')==info['passed'] and statuses.count('failed')==info['failed']
            entry.update(test_report_version=2,entry_errors=0,arms=info['arms'], passed=info['passed'], failed=info['failed'])
        else:
            assert info['lean_certify_ok'] and info['verification_mode']=='lean4'
            entry.update(approved=info['lean_approved_sites'], sites=info['lean_total_sites'], residual=info['lean_total_sites']-info['lean_approved_sites'])
    if 'test result: ok.' in p.stdout:
        entry['ignored'] = sum(map(int,re.findall(r'0 failed; (\d+) ignored',p.stdout)))
        entry['passed'] = sum(map(int,re.findall(r'test result: ok\. (\d+) passed',p.stdout)))
    if args[0]=='cargo' and args[-1] in ('exact-plan','exact-plan-observe'):
        totals={k:entry[k] for k in ('passed','ignored')}
        assert totals['passed']>0
        if rung==2: report.setdefault('stock_suites',{})[args[-1]]=totals
        if rung==3: assert totals==report['stock_suites'][args[-1]],totals
    return p.stdout

def harvest(bench=False):
    log = run(2,'cargo','test','--offline','--locked','-p','exact-plan','--test','digest',
              '--message-format=json',*(['--release'] if bench else []),cwd=rust)
    if not bench: report['test_cases']=report['commands'][-1]['passed']
    libs = {}
    stock = None
    for line in log.splitlines():
        if line.startswith('{'):
            item = json.loads(line)
            if 'exact-plan' in item.get('package_id','') and item.get('target',{}).get('name')=='build-script-build':
                stock = item['filenames'][0]
            for file in item.get('filenames', []):
                if file.endswith('.rlib'):
                    libs[Path(file).name[3:].split('-')[0]] = Path(file)
    for name, path in [('digest.rs',rust/'plan/build/digest.rs'),
                       ('harvest.rs',src/'oracle/harvest.rs')]:
        (work/name).symlink_to(path)
    flags = ['-Ldependency='+str(p) for p in sorted(set(f.parent for f in libs.values()))]
    for name in ['exact_plan','serde_json','sha2']:
        flags.extend(['--extern',name+'='+str(libs[name])])
    if bench:
        (work/'format.json').symlink_to(rust/'plan/tables/format.json')
        (work/'bridge.rs').symlink_to(src/'oracle/adapter/digest.rs')
        (work/'bench.rs').symlink_to(src/'oracle/bench.rs')
        env['SCHEMA_BINDINGS'] = str(work/'schemaabi/schema.rs')
        run(0,run(0,'rustup','which','rustc',cwd=rust).strip(),'--edition=2021','bench.rs',
            '-Copt-level=3','-Clto=thin','-Ccodegen-units=1',*flags,'-L.','-lstatic=schema')
        print('rust_ns,k_ns,rust_control_ns,value_ns')
        print(run(0,'./bench'))
        (work/'heap.rs').symlink_to(src/'oracle/heap.rs')
        run(0,run(0,'rustup','which','rustc',cwd=rust).strip(),'--edition=2021','bench.rs',
            '--cfg','accounting','-Copt-level=3','-Clto=thin','-Ccodegen-units=1',*flags,
            '-L.','-lstatic=schema','-o','heap')
        print(run(0,'./heap'))
        return
    run(2,run(2,'rustup','which','rustc',cwd=rust).strip(),'--edition=2021','harvest.rs',*flags)
    (work/'harvest_flags.json').write_text(json.dumps(flags))
    from reference import reference, grammar_flags
    reference(work,rust)
    (work/'grammar_flags.json').write_text(json.dumps(grammar_flags(log)))
    (work/'scale.rs').symlink_to(src/'oracle/scale.rs')
    run(2,'rustc','--edition=2021','-O','scale.rs',*flags,'-L.','-lstatic=schema')
    report['sorted_object_ns']=[dict(zip(('keys','bytes','rust','k'),map(int,row.split(','))))
                                for row in run(2,'./scale').splitlines()]
    (work/'cross.rs').symlink_to(src/'oracle/cross.rs')
    run(2,run(2,'rustup','which','rustc',cwd=rust).strip(),'--edition=2021','cross.rs',
        *flags,'-L.','-lstatic=schema')
    report['digest_comparisons']=int(run(2,'./cross'))
    assert report['digest_comparisons']==10800
    vectors = run(2,'./harvest')
    assert vectors.encode()==gzip.decompress((src/'oracle/vectors.gz').read_bytes())
    assert stock
    from validate import validate
    report['schema_variants'] = validate(run, work, rust, stock)
    report['reference_command'] = '$CARGO_TARGET_DIR/.../build_script_build in $WORK/reference for each schema variant'
    report['vectors_sha256'] = hashlib.sha256(vectors.encode()).hexdigest()
    for crate in ['exact-plan','exact-plan-observe']:
        run(2,'cargo','test','--offline','--locked','-p',crate,cwd=rust)
    return vectors

def join(*parts):
    from mutate import read
    return '\n'.join(read(src/p) for p in parts)

def build(name, code, wasm=False):
    path = name+'.lsrk'
    # Duplicate private names have passed the compiler's front end.
    decls = re.findall(r'(?m)^(?:pub )?(?:fn|record|const|sum) (\w+)',code)
    assert len(decls)==len(set(decls)),name
    report.setdefault('source_sha256',{})[name]=hashlib.sha256(code.encode()).hexdigest()
    (work/path).write_text(code)
    for target in ['native64'] + (['wasm32'] if wasm else []):
        option = '--target='+target
        run(1,laser,'verify',path,option,'--lean','--json')
        output = ['-o', name+'.wasm'] if target=='wasm32' else ['--emit-abi',name+'abi','--static-lib','lib'+name+'.a']
        run(1,laser,'build',path,option,'--lean','--release',*output)

def replay(name, code, mutations):
    (work/(name+'.lsrk')).write_text(code)
    run(2,laser,'test',name+'.lsrk','--json')
    for i,(old,new) in enumerate(mutations):
        assert old in code
        path = name+str(i)+'.lsrk'
        start = code.index('fn plan_rows_new(') if name=='tables' else 0
        assert old in code[start:]
        (work/path).write_text(code[:start]+code[start:].replace(old,new,1))
        run(2,laser,'test',path,'--json',reject=True)
        report['commands'][-1]['mutation'] = [old,new]
        if name=='short' and i>=5:
            report['commands'][-1]['reviewer_mutant'] = ['s1','s2','s4','s7','s4b','M16'][i-5]

def mutation_record():
    from faults import identity, read_tsv, sweep
    from build_mutate import build_cases
    from diagnostic import joined as cause_cases
    inputs=identity(src)
    path=src/'oracle/mutations.tsv'
    history=json.loads((src/'oracle/history.json').read_text())
    results={}
    sources={}
    host=[platform.system(),platform.machine()]
    # Linux and macOS binaries at one source pin have distinct digests.
    # Never reuse another host's measurements as local measurements.
    fresh=set()
    for index,info in enumerate(history):
        assert info['pin']==report['compiler_pin'], 'stale mutation compiler pin'
        if info['host']==host:
            assert info['compiler']==report['compiler_sha256'], 'stale mutation compiler binary'
        else:
            fresh.update(info['files'])
        rows=[l for l in path.read_text().splitlines() if l.split('\t')[0] in info['files']]
        assert hashlib.sha256(('\n'.join(rows)+'\n').encode()).hexdigest()==info['sha256']
        for p,h in info['inputs'].items():
            assert inputs[p]==h, f'mutation input changed: {p}'
        for name,record in info['files'].items():
            assert name not in results
            if name in ('driver.lsrk','handoff.lsrk','reason.lsrk'):
                joined=cause_cases(True) if name=='reason.lsrk' else build_cases(Path(name).stem)
                assert hashlib.sha256(joined.encode()).hexdigest()==info['joined'],name
            else:
                assert 'schema/'+name in info['inputs']
            results[name]=record
            sources[name]=index
    lines={p.name:p.read_text().splitlines() for p in src.glob('*.lsrk')}
    with path.open() as stream:
        faults=list(csv.DictReader(stream,delimiter='\t',quoting=csv.QUOTE_NONE))
    with (src/'mutation-survivors.tsv').open() as stream:
        notes=list(csv.DictReader(stream,delimiter='\t',quoting=csv.QUOTE_NONE))
    key=lambda f:tuple(f[k] for k in ('file','line','was','became'))
    assert all(n['reason'] for n in notes)
    assert sorted(map(key,notes))==sorted(key(f) for f in faults if f['result']=='SURVIVED')
    for f in faults:
        assert f['result'] in ('refused','SURVIVED')
        assert lines[f['file']][int(f['line'])-1].strip()==f['source']
    counts={p:sum(f['file']==p for f in faults) for p in lines}
    assert all(n or p=='cursor.lsrk' for p,n in counts.items())
    assert set(results)==set(lines), 'incomplete sweep or mutation sources changed'
    for name,count in counts.items():
        survivors=sum(f['file']==name for f in notes)
        assert results[name]==dict(seeded=count,survived=survivors,exit=int(survivors>0))
    stable=lambda row:tuple(row[k] for k in ('file','line','class','was','became','result','source'))
    folders=list(filter(None,env.get('SCHEMA_MUTATION_DIR','').split(os.pathsep)))
    if fresh and not folders:
        folders.append(sweep(src,work,[Path(f).stem for f in fresh]))
    verified=set()
    for folder in folders:
        info=json.loads(Path(folder,'summary.json').read_text())
        assert info['pin']==report['compiler_pin'] and info['compiler']==report['compiler_sha256']
        assert info['inputs']==inputs
        verified.update(info['files'])
        for name,record in info['files'].items():
            assert record==results[name]
            runs=read_tsv(Path(folder)/Path(name).with_suffix('.tsv'))
            assert sorted(map(stable,runs))==sorted(stable(f) for f in faults if f['file']==name)
    assert fresh<=verified, 'missing local mutation sweep for another platform'
    assert 0<len(results) and all(len(h['compiler'])==64 for h in history)
    return dict(run='local replay' if verified else 'recorded',files=results,run_index=sources,
                local_files=sorted(verified),local_compiler=report['compiler_sha256'],
                compilers=[dict(pin=h['pin'],sha256=h['compiler']) for h in history],
                command='./check.sh mutations STEM (oracle/history.json selects the compiler per file)',
                inputs=inputs,seeded=counts,refused=len(faults)-len(notes),equivalent=len(notes),
                sha256=hashlib.sha256(path.read_bytes()).hexdigest())

def main():
    if not emit_only:
        report['rustc'] = run(1,'rustc','--version',cwd=rust).strip()
        if env.get('RUSTUP_TOOLCHAIN'):
            assert report['rustc'].split()[1]==env['RUSTUP_TOOLCHAIN'].split('-')[0],report['rustc']
        report['compiler_pin']=env.get('K_PIN') or env.get('LASER_PIN')
        assert report['compiler_pin'], 'set K_PIN or LASER_PIN from the compiler environment'
        report['exact3_pin']=env.get('EXACT3_PIN') or run(1,'git','rev-parse','HEAD',cwd=rust).strip()
    label=(src/'vendor/base/snapshot').read_text().strip()
    snapshots=src.parent.parent/'base'/'snapshot'
    shared=max((p for p in snapshots.glob('*') if p.is_dir() and p.name.isdigit()),
               key=lambda p:int(p.name),default=None)
    snapshot=shared.name if shared else label
    report['base_snapshot']=snapshot
    known=json.loads((src/'oracle/base.json').read_text())
    files={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in (src/'vendor/base').glob('*.lsrk')}
    assert files in known.values(),'schema base files differ from recorded hashes'
    for name in sorted(files):
        if shared:
            assert (src/'vendor/base'/name).read_bytes()==(shared/name).read_bytes(),name
        print(name,'matches base snapshot',snapshot)
    report['base_sha256']=files
    code = join('vendor/base/fields','vendor/base/text','vendor/base/number','vendor/base/radix','vendor/base/pull','vendor/base/ignore','vendor/base/json','vendor/base/digest','cursor','hash','json','digest','value')
    if sys.argv[1:]==['bench']:
        build('schema',code)
        return harvest(True)
    generator = join('../types')+'\n'+code+'\n'+join('codec','emit','typed','validate','runtime','descriptors','constants','vocab','rust','generate','handoff','driver','reason')
    build('schema',generator,True)
    env['SCHEMA_BINDINGS'] = str(work/'schemaabi/schema.rs')
    (work/'format.json').write_bytes(gzip.decompress((src/'inputs/format.json.gz').read_bytes()))
    if sys.argv[1:]==['emit']:
        run(1,'node',src/'oracle/wasm.js','emit')
    else:
        assert (rust/'plan/tables/format.json').read_bytes()==(work/'format.json').read_bytes()
        run(1,'rustc','--edition=2021',src/'oracle/emit.rs','-L.','-lstatic=schema','-o','emit')
        run(1,'./emit')
        wasm = run(1,'node',src/'oracle/wasm.js')
        report['wasm_matched_bytes'] = dict(re.findall(r'([\w.]+) matched (\d+)',wasm))
    outputs=json.loads((src/'oracle/outputs.json').read_text())
    assert len(outputs)==3
    for name,digest in outputs.items():
        assert hashlib.sha256((work/name).read_bytes()).hexdigest()==digest,name
    report['output_sha256']=outputs
    from layout import audit, projections
    report['layout'] = audit(src,work)
    typed = (work/'typed.lsrk').read_text()
    assert typed.count('_read(t:') == 60
    build('wire',join('../types','wire'),True)
    wire=run(1,'node',src/'oracle/wire.js')
    report['wasm_wire_cases']=int(wire.split()[-1])
    assert report['wasm_wire_cases']==240
    # Compile one hosted translation unit. Removing @export_abi alone
    # leaves global base symbols in the object code.
    rows = generator+'\n'+join('../entry','../reader','../writer','../debug','../pool','wire','rows')+'\n'+(work/'constants.lsrk').read_text()+'\n'+typed
    for name in ['typed.lsrk','constants.lsrk']:
        assert (work/name).read_bytes()==(src.parent/'generated'/name).read_bytes(),name
    envelope=src.parent/'envelopes'
    parts=['../envelopes/'+Path(name).stem for name in (envelope/'order').read_text().split()]
    build('rows', rows+'\n'+join(*parts), True)
    symbols=run(1,'nm','-g','librows.a')
    defined=re.findall(r'(?m)\bT _?(laser_\w+)$',symbols)
    assert len(set(defined))==len(defined)
    report['hosted_definitions']={n:defined.count('laser_'+n) for n in
        ['base_ascii','base_scalar','base_validate','base_case','plan_schema_digest','plan_schema_rows_unpack']}
    assert set(report['hosted_definitions'].values())=={1},report['hosted_definitions']
    report['wasm_store_cases']=int(run(1,'node',src/'oracle/store.js').split()[-1])
    assert report['wasm_store_cases']==30
    if sys.argv[1:]==['integration']:
        from integrate import integrate
        harvest()
        return integrate(run,work,rust,src)
    if sys.argv[1:]==['emit']:
        print(work/'typed.lsrk')
        return
    vectors, row_vectors = harvest().split('// rows')
    row_vectors, meta = row_vectors.split('// metadata')
    replay('handoff',generator+'\n'+join('oracle/handoff_test','oracle/driver_test'),[
        ('value: digest.bits','value: digest.bits^1'),
        ('if after==0 or after==5:', 'if after==0:')])
    from diagnostic import joined, vectors as cause_vectors
    replay('causes',joined(False),[('format: unknown codec','format: unkn0wn codec')])
    # New consumers use the lead's published modules. Keep them in a
    # separate directory from the existing, joined rows.lsrk library.
    shared=src/'../shared'
    run(2,'python3','-B',shared/'publish.py','--check')
    consumer=work/'consumer'
    consumer.mkdir()
    for name in ['records.lsrk','rows.lsrk']:
        shutil.copy(shared/name,consumer)
    shutil.copy(src/'oracle/imported.lsrk',consumer)
    run(2,laser,'test','imported.lsrk','--json',cwd=consumer)
    report['import_sha256']={name:hashlib.sha256((consumer/name).read_bytes()).hexdigest()
        for name in ['records.lsrk','rows.lsrk','imported.lsrk']}
    replay('generation',generator+'\n'+join('oracle/small','oracle/descriptor_limits'),[
        ('s[version]!=55','s[version]!=54'),('48+plan_schema_width(tag)','49+plan_schema_width(tag)'),
        ('Operand::Idx(', 'Operand::Enum('),('StdlibDefault::Number(f64::MAX)','StdlibDefault::Number(0.0)'),
        ('group==5 and ext','group==5 and not ext'),('wire==index','wire!=index'),
        ('byte<=122','byte<=121'),('s[a+1]==92 and s[a+2]==34','s[a+1]==92')])
    # Additional native executable probes cover all short writes without
    # repeating the expensive capacity sweep in the interpreter.
    from capacity import capacity
    from refusals import validation_cases
    extra=validation_cases()+'\n'+'\n'.join(capacity(n) for n in ['constants','typed','rust','vocab'])
    causes=join('oracle/reason_test')+'\n'+cause_vectors()
    report['native_cause_tests']=len(re.findall(r'^pub fn test_',causes,re.M))
    extra+='\n'+causes
    probes=re.findall(r'^pub fn (test_\w+)\(',extra,re.M)
    entry='pub fn main() -> u32:\n\tfacets no_gc, fuel\n'
    entry+=''.join(f'\tif not {name}(): return {i+1}\n' for i,name in enumerate(probes))+'\treturn 0\n'
    (work/'limits.lsrk').write_text(generator+'\n'+join('oracle/small')+'\n'+extra+'\n'+entry)
    run(2,laser,'build','limits.lsrk','--exe','limits')
    assert run(2,'./limits').strip()=='0'
    report['native_limit_tests']=len(probes)-report['native_cause_tests']
    bound='plan_schema_count(s:, ends:, arr: tables)>128'
    for label,guard,new in [('n4',bound,bound.replace('>128','>129')),('n4b',bound,bound.replace('>128','>=128')),
                            ('M7','return x<=y and y<=4294967295','return x<y and y<=4294967295'),
                            ('M8','if op and base_compare(a: text, b: b"Stdlib")','if base_compare(a: text, b: b"Stdlib")')]:
        old=(work/'limits.lsrk').read_text()
        assert old.count(guard)==1
        (work/(label+'.lsrk')).write_text(old.replace(guard,new))
        run(2,laser,'build',label+'.lsrk','--exe',label)
        failed=int(run(2,'./'+label))
        assert 0<failed<=len(probes) and probes[failed-1].startswith(('test_plan_limit_','test_plan_validation_'))
        report['commands'][-1].update(mutation=[guard,new],reviewer_mutant=label,failed_probe=probes[failed-1])
    replay('metadata',generator+'\n'+join('oracle/metadata_test')+'\n'+meta,[])
    if sys.argv[1:]==['meta']: return
    replay('projections',rows+'\n'+projections(work),[])
    replay('tables',rows+'\n'+join('oracle/arena_probe','oracle/rows_test')+'\n'+row_vectors,[
        ('as_u64(data[pos+j])<<(j*8)','as_u64(data[pos+j])<<(j*7)'),('it.back-=1','it.front+=1'),('fresh.rows+=1','fresh.rows+=2'),
        ('cells[p+j]=row[j]','cells[p+j]=0')])
    report['files'].update({'plan/build.rs':1,'plan/build/rows.rs':2})
    if sys.argv[1:]==['rows']: return
    tests = code+'\n'+join('oracle/digest_test')+'\n'
    shutil.copy(src/'cursor.lsrk',work)
    imported = 'from "cursor.lsrk" import PlanSchemaCursor\n'+tests.replace(join('cursor'),'')
    replay('hashes',imported+vectors,[])
    replay('short',tests+vectors.split('// short')[1],[
        ('s[i+1]==95','s[i+1]==96'),('s[ext]!=116','s[ext]==116'),
        ('n: as_u64(i)','n: as_u64(i)+1'),('FORMAT.SHA256','FORMAT.SHA257'),
        ('hash.read_u32_le(4)','hash.read_u32_le(3)'),
        ('not ops and s[ext]!=116','not ops and s[ext]==102'),
        ('ops and s[ext]==110','ops and s[ext]!=34'),
        ('else if n>0 and s[n-1]==44:', 'else if n>0 and s[n-1]==45:'),
        ('if name==s.len or s[name]==110:', 'if name==s.len: return false\n\tif s[name]==110:'),
        ('w.pos>0 and dst[w.pos-1]==44:', 'w.pos>0 and dst[w.pos-1]==45:'),
        ('if ext==s.len or s[ext]==110: return 2','if ext==s.len: return 2')])
    from integrate import integrate
    report['adapter_probes']=integrate(run,work,rust,src)
    report['files'] = {path:2 for path in ['plan/build.rs','plan/build/digest.rs','plan/build/rows.rs','plan/tests/digest.rs']}
    report['files']['plan/build.rs']=3
    report['files']['plan/build/digest.rs']=3
    report['files']['plan/tests/digest.rs']=3
    report['integration_scope'] = 'K drives the build. Rust performs std::fs, std::env and stdout calls, marshals companion arguments, lends Value nodes and owns Vec<R> and its mutable loans. See coverage.csv.'
    report['adapter_vectors_sha256']=report['vectors_sha256']
    report['mutations_rejected'] = sum('mutation' in cmd for cmd in report['commands'])
    report['three_arm_tests'] = sum(cmd.get('passed',0) for cmd in report['commands'] if 'arms' in cmd and 'mutation' not in cmd)
    from validate import ACCEPTED
    accepted=sum(label in ACCEPTED for label in report['schema_variants'])
    assert report['adapter_probes']['projected']==accepted
    report['schema_inputs']=dict(accepted=accepted,rejected=len(report['schema_variants'])-accepted)
    report['adapter'] = 'oracle/integrate.py replaces build.rs and build/digest.rs, bypasses collection/account via plan_env_build, removes build/rows.rs and verifies byte-identical tests'
    report['pins_sha256'] = {p:hashlib.sha256((rust/p).read_bytes()).hexdigest() for p in report['files']}
    report['rust_lines']={p:(rust/p).read_bytes().count(b'\n') for p in report['files']}
    report['compiler_sha256'] = hashlib.sha256(Path(shutil.which(laser)).read_bytes()).hexdigest()
    report['separate_kmutate_runs']=mutation_record()
    report['ok'] = True

try:
    main()
finally:
    if len(sys.argv)==1:
        (work/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
        # The lead collects a new receipt from its disposable copy.
        if not (src/'evidence.json').exists():
            shutil.copy(work/'evidence.json',src/'evidence.json')
        print('Receipt',work/'evidence.json',flush=True)

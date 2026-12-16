import gzip
import json
import collections
import csv
import os
import re
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tempfile
from replay import tests
from vendor import policy, verify_dependencies, bytecode_dependencies
from bench import bench
from samples import check_samples
from portable import audit_source, wasm
from integrate import integration, baseline, parity

env = os.environ
scratch = Path(env['TMPDIR']).resolve()
work = Path(tempfile.mkdtemp(dir=scratch))
rust = Path(env['RUST_TREE']).resolve() if env.get('RUST_TREE') else None
laser = env['LASER']
commands = []
sdk = env.get('MAC_TEST_SDK')


def run(*args, cwd=work, expected=0):
    args = list(map(str, args))
    options = env.copy()
    if args[0] == laser and sdk:
        options['SDKROOT'] = str(sdk)
    label = ' '.join(args).replace(laser, '$LASER').replace(str(work), '$WORK')
    if rust:label=label.replace(str(rust), '$RUST_TREE')
    if args[0] == 'rustc' and '-L' in args:
        label = f'rustc -O --edition=2021 oracle/{args[3]} --extern exact_macos=<cargo artifact> -L <cargo dependencies> -o {args[5]}'
        if '--test' in args:label+=' --test'
    print(label, flush=True)
    proc = subprocess.run(args, cwd=cwd, env=options, text=True, capture_output=True)
    commands.append(dict(command=label, status=proc.returncode))
    if proc.returncode != expected:
        print(proc.stdout[-1500:], proc.stderr[-2000:])
        raise RuntimeError(label)
    return proc.stdout


def oracle(probe_only=False):
    data = run('cargo', 'build', '--offline', '--locked', '-p', 'exact-macos',
               '--message-format=json-render-diagnostics', cwd=rust)
    libs = {}
    dirs = set()
    for row in map(json.loads, data.splitlines()):
        if row.get('reason') == 'compiler-artifact':
            for name in row['filenames']:
                if name.endswith(('.rlib', '.dylib', '.so')):
                    libs[row['target']['name']] = Path(name)
                    dirs.add(Path(name).parent)
    for file in ('names.rs', 'emit.rs', 'harvest.rs', 'links.rs', 'vary.rs', 'adapter/flags.rs', 'adapter/meta.rs','adapter/queries.rs', 'config_cases.rs','extra.rs','generated.rs','adapter/options.rs','adapter/defaults.rs','adapter/documents.rs','web_cases.rs','publish_cases.rs','adapter/recipe.rs','adapter/reserve.rs'):
        shutil.copyfile(Path('oracle', file), work / Path(file).name)
    shutil.copyfile('vendor/engine/core-plan/bytecode/oracle/adapter/tables.rs',work/'tables.rs')
    from metadata import publication, prebuilt
    from integrate import replace
    for tag in ['stock','k']:
        shutil.copyfile(rust/'host/macos/src/publish.rs',work/(tag+'_publish.rs'))
        shutil.copyfile(rust/'host/macos/src/prebuilt.rs',work/(tag+'_pack.rs'))
    prebuilt(work/'k_pack.rs',replace)
    shutil.copyfile('oracle/pack_effects.rs',work/'pack_effects.rs')
    publication(work/'k_publish.rs',replace)
    literal=Path('oracle/adapter/entry.rs').read_text()
    (work/'literal.rs').write_text(literal[literal.index('pub(crate) fn literal_string'):literal.index('fn workspace_json')].replace('note("at_selection_literal_string");',''))
    build_source=(rust/'host/macos/src/build.rs').read_text()
    resources=(rust/'host/macos/src/resources.rs').read_text()
    helpers='use std::collections::BTreeMap;\n'
    for fn in ['sha256_hex','swift_job_flags']:
        start=build_source.index('fn '+fn+'(')
        helpers+=build_source[start:build_source.index('\n}',start)+2]+'\n'
    start=resources.index('fn folded(')
    helpers+=resources[start:resources.index('\n}',resources.index('fn reserve('))+2]
    selection=(rust/'host/macos/src/select.rs').read_text()
    menu=selection.split('fn plan_uses_menu_placement(',1)[1]
    helpers+='\nfn menu(value:&str,token:&str)->bool{\n'+menu[menu.index('        let (before, after)'):menu.index('\n    })\n}')]+ '\n}\n'
    (work/'stock_helpers.rs').write_text(helpers)
    reader=(rust/'host/macos/src/reader.rs').read_text()
    body=reader[reader.index('        if let Some((header, _)) = src.split_once'):reader.index('        let file = root')]
    (work/'document_ref.rs').write_text('fn document(src:&str)->Result<i64,i64>{let refuse=|_:&str|-2i64;\n'+
        body.replace('continue;', 'return Ok(-1);')+'Ok((src.len()-path.len()) as i64)}')
    pack_source=(rust/'host/macos/src/prebuilt.rs').read_text()
    (work/'stock_record.rs').write_text(pack_source[pack_source.index('#[derive('):pack_source.index('fn digest(')])
    shutil.copyfile('oracle/pack_cases.rs',work/'pack_cases.rs')
    private = ['plist','calls','reader','native_views','launch','updates']
    (work/'private.rs').write_text(''.join(
        f'#[path={json.dumps(str(rust / "host/macos/src" / (m+".rs")))}] mod {m};\n'
        for m in private))
    args = ['rustc', '-O', '--edition=2021', 'harvest.rs', '-o', 'harvest', '-Lnative=.', '-lstatic=mac']
    for lib in ['contract','exact_apple_tool','exact_core_plan','exact_js_ts_build','exact_plan',
                'exact_schema','exact_pkg_webview','serde','serde_json','icu_normalizer','icu_casemap','sha2','libc','tempfile']:
        args += ['--extern', f'{lib}={libs[lib]}']
    args += ['--extern', f'exact_macos={libs["exact_macos"]}']
    for path in sorted(dirs):
        args += ['-L', f'dependency={path}']
    if probe_only or len(sys.argv)==1 or 'probe' in sys.argv:
        from faults import build_probe
        build_probe(work,rust,args,run)
        if probe_only or 'probe' in sys.argv:return
    run(*args)
    env.pop('EXACT_HOURLY_SWIFT_CACHE',None)
    if 'native' not in sys.argv:
        comparisons=json.loads(run('./harvest', rust / 'host/macos','generated'))
        print(comparisons,flush=True)
        (work/'generated.json').write_text(json.dumps(comparisons))
        if 'generated' in sys.argv:return
    output = run('./harvest' , rust / 'host/macos')
    for file in [*work.glob('case*.*'), work/'links.tsv', work/'config.tsv', work/'extra.tsv', work/'permissions.tsv']:
        path = Path('oracle') / file.name
        compressed=path.suffix=='.swift'
        if compressed: path=path.with_suffix('.swift.gz')
        if 'record' in sys.argv:
            data=file.read_bytes()
            path.write_bytes(gzip.compress(data,mtime=0) if compressed else data)
        expected=path.read_bytes()
        assert file.read_bytes()==(gzip.decompress(expected) if compressed else expected),path
    if 'native' in sys.argv:
        print('native differential', (work/'link_count').read_text())
        return 0
    target = Path('oracle/names.tsv')
    if 'record' in sys.argv:
        target.write_text(output)
    if not output or output != target.read_text():
        raise ValueError('Rust oracle differs from committed names.tsv')
    generated = (work/'emit.tsv').read_bytes()
    if 'record' in sys.argv:
        Path('oracle/emit.tsv').write_bytes(generated)
    if not generated or generated != Path('oracle/emit.tsv').read_bytes():
        raise ValueError('Rust emitters differ from committed vectors')
    return len(output.splitlines())


def joined(paths):
    code=policy()+bytecode_dependencies()+'\n'.join(Path(p).read_text() for p in paths)
    code=re.sub(r'^from .* import .*$', '', code, flags=re.M)
    return re.sub(r'^(  )+', lambda m: '\t'*(len(m[0])//2), code, flags=re.M)


def source():
    paths = Path('order').read_text().split()
    if 'KMUTATE_ROOT' in env:
        return joined(paths)
    verify_dependencies()
    latest = max(Path('../../base/snapshot').glob('[0-9]*'))
    for path in Path('vendor/base').glob('*.lsrk'):
        if path.read_bytes() != (latest / path.name).read_bytes():
            raise ValueError(f'stale vendor file {path}')
        print(path, 'base', latest.name)
    return joined(paths)


def build(code):
    (work / 'mac.lsrk').write_text(code)
    result = json.loads(run(laser, 'build', 'mac.lsrk', '--release', '--lean', '--emit-abi',
                            'abi', '--static-lib', 'libmac.a', '--json'))
    assert result['ok'] and result['verification_mode'] == 'lean4'
    return dict(approved=result['lean_approved'], residual=result['portable_k']['residual_sites'],
                ir_hash=result['ir_hash'])


def replay(code, mutate=False, cases=None):
    (work / 'replay.lsrk').write_text(code + '\n' + '\n'.join(tests() if cases is None else cases))
    result = json.loads(run(laser, 'test', 'replay.lsrk', '--pilot-fuel','30000000','--native-timeout-ms','3600000','--json', expected=1 if mutate else 0))
    from test_report import completed
    completed(result, work/'replay.lsrk',mutate,'replay.lsrk')
    assert result['fuel_exhausted']==0 and (mutate or result['passed']>0)
    return result


def sweep_summary():
    summary={}
    for path in sorted(Path('oracle').glob('*-mutations.tsv')):
        rows=list(csv.DictReader(path.open(), delimiter='\t'))
        summary[path.name.split('-')[0]]=dict(collections.Counter(r['result'] for r in rows))
    return summary


def integrated():
    result=integration(rust,work,scratch)
    Path('integration.json').write_text(json.dumps(result,indent=2)+'\n')
    missing=result['exact-macos']['bypass']['missing']
    if missing:
        print('Missing K returns or bypass assertions:',missing,flush=True)
        raise SystemExit(2)
    return result


def failed(result):
    return any(r['status'] or not r['passed'] for r in result.values())


def main():
    code = source()
    scan=audit_source(code)
    if 'wasm' in sys.argv:
        print(wasm(run,laser,work,code))
        return
    if 'replay' in sys.argv:
        print(replay(code))
        return
    lean = build(code)
    if 'build' in sys.argv:
        print(lean)
        return
    if 'host' in sys.argv or 'integrate' in sys.argv or len(sys.argv)==1:
        from host_cases import host_cases
        host_cases(work,rust,lean)
        if 'host' in sys.argv: return
    generated = bench(run, rust, work, 'bench' in sys.argv)
    if 'bench' in sys.argv:
        return
    if 'probe' in sys.argv:
        oracle(probe_only=True)
        return
    if 'integrate' in sys.argv:
        oracle(probe_only=True)
        stock=baseline(rust,scratch)
        result = integrated()
        comparison=parity(stock,result)
        # Refresh only the integrated evidence for an unchanged K build.
        path=Path('evidence.json')
        if path.exists():
            previous=json.loads(path.read_text())
            if (previous['rung1']==lean and previous['rust']==env['EXACT3_PIN']
                    and previous['compiler']==env['LASER_PIN']
                    and previous['rustc']==run('rustc','--version').strip()
                    and previous['host']==platform.platform()):
                previous.update(rung3=result,rung3_passed=not failed(result),
                                reference_failures=stock,comparison=comparison)
                path.write_text(json.dumps(previous,indent=2)+'\n')
        if not all(r["matches"] for r in comparison.values()):
            raise SystemExit(1)
        return
    count = oracle()
    if 'native' in sys.argv or 'generated' in sys.argv: return
    result = replay(code)
    portable=wasm(run,laser,work,code)
    assert result['passed'] >= count
    mutations = {}
    for original, change in [('c==95', 'c==94'), ('b"ExactApp"', 'b"exactApp"')]:
        segment=Path('config.lsrk').read_text()
        assert segment.count(original) == 1 and code.count(segment)==1
        mutant=code.replace(segment,segment.replace(original,change))
        mutations[original] = replay(mutant, True)['failed']
    # These two audit mutations formerly passed replay. Isolate the
    # boundary and offending plan so another assertion cannot mask either.
    from replay import link_cases
    boundary=Path('oracle/protocol.lsrk').read_text().split('pub fn test_mac_documents_leaf_boundary()',1)[1]
    boundary='pub fn test_mac_documents_leaf_boundary()'+boundary.split('\npub fn ',1)[0]
    plan=[test for test in link_cases() if test.startswith(('fn mac_check_link(', 'pub fn test_mac_links_plan_21_false('))]
    assert len(plan)==2
    heap=['pub fn '+case for case in Path('oracle/protocol.lsrk').read_text().split('pub fn ')
          if case.startswith('test_mac_launch_heap_')]
    backslash=['pub fn '+case for case in Path('oracle/protocol.lsrk').read_text().split('pub fn ')
               if case.startswith('test_mac_documents_backslash_')]
    assert len(heap)==len(backslash)==2
    for file,original,change,cases in [
        ('launch','while i<end/2:', 'while i<(end-1)/2:',heap),
        ('launch','var root=end/2','var root=end/2-end/4',heap),
        ('documents',' or c==92','',backslash),
        ('documents','leaf.len>4','leaf.len>=4',[boundary]),
        ('links_optional','(status_items and dialogs)','(status_items)',plan),
    ]:
        segment=Path(file+'.lsrk').read_text()
        assert segment.count(original)==1 and code.count(segment)==1
        mutant=code.replace(segment,segment.replace(original,change))
        mutations[original]=replay(mutant,True,cases)['failed']
    vectors={key:len(Path('oracle/'+key+'.tsv').read_text().splitlines())
             for key in ['config','extra','permissions','emit','links','names']}
    evidence=dict(rust=env['EXACT3_PIN'], compiler=env['LASER_PIN'], rustc=run('rustc','--version').strip(),
                  host=platform.platform(), commands=commands, rung1=lean, source_scan=scan, wasm=portable,
                  rung2=dict(pack_cases=int((work/'pack_count').read_text()),publication_cases=int((work/'publish_count').read_text()),web_cases=int((work/'web_count').read_text()),worker_plans=int((work/'worker_count').read_text()),native_links=int((work/'link_count').read_text()), generated=generated,
                             parsers=json.loads((work/"generated.json").read_text()), vectors=vectors, replay=result, refused=mutations,
                             sweep_commands=['./check.sh sweeps'], recorded_sweeps=sweep_summary()),
                  rung3='unverified')
    print(lean,result,mutations,flush=True)
    if 'differential' in sys.argv or 'record' in sys.argv:
        (scratch/'differential.json').write_text(json.dumps(evidence,indent=2)+'\n')
        return
    from shared_check import check_shared
    evidence["shared"]=check_shared()
    evidence["shared"]["rust_preflight_cases"]=int((work/'preflight_count').read_text())
    evidence["reference_failures"]=baseline(rust,scratch)
    evidence['rung3']=integrated()
    evidence['rung2']['recorded_sweeps']=sweep_summary()
    evidence['rung2']['sweep_compilers']=check_samples()
    evidence['comparison']=parity(evidence['reference_failures'],evidence['rung3'])
    evidence['rung3_passed']=not failed(evidence['rung3'])
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
    if not all(r['matches'] for r in evidence['comparison'].values()): raise SystemExit(1)


if __name__ == '__main__':
    main()
    shutil.rmtree(work)

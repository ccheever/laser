import control, integrate, project, randomized, reports, verify, sweep, trees
import csv, gzip, hashlib, sys
from collections import Counter
import json
import os
import platform
import re
import shutil
import struct
import subprocess as sp
from pathlib import Path

root = Path.cwd()
work = Path(os.environ['TMPDIR'])
tree = Path(os.environ.get('RUST_TREE','.')).resolve()
cli = tree / 'contract/cli'
laser = os.environ['LASER']
commands = []
if platform.system() == "Darwin": os.environ["CCC_OVERRIDE_OPTIONS"] = "x-fuse-ld=lld"


def run(*cmd, cwd=work, **kw):
    if cmd[0] == 'rustc' and '--extern' in cmd:
        commands.append(' '.join(cmd[:cmd.index('-L')])+' <Cargo dependencies> '+' '.join(cmd[cmd.index('--extern')+2*cmd.count('--extern'):]))
    else:
        label = ' '.join(map(str,cmd)).replace(str(work),'$TMPDIR').replace(str(root),'.').replace(laser,'$LASER')
        commands.append(label if len(label)<360 else label.split('--wasm-export')[0].split(' test_cli_')[0]+' <all test names>')
    proc = sp.run(cmd, cwd=cwd, stdout=sp.PIPE, text=True, **kw)
    if proc.returncode:
        print(proc.stdout[-1800:])
        proc.check_returncode()
    return proc.stdout


def build():
    data = run('cargo', 'test', '--locked', '--offline', '-p', 'contract',
               '--test', 'it', '--test', 'vnext', '--no-run', '--message-format=json', cwd=tree)
    deps = {}
    dirs = set()
    for item in map(json.loads, data.splitlines()):
        if item['reason'] != 'compiler-artifact':
            continue
        for name in item['filenames']:
            dirs.add(Path(name).parent)
            if name.endswith('.rlib'):
                deps[item['target']['name']] = Path(name)
    args = []
    for path in sorted(dirs):
        args.extend(['-L', 'dependency=' + str(path)])
    for name in sorted(n for n in deps if n.startswith(('contract','exact_')) or n=='serde_json'):
        args.extend(['--extern', name + '=' + str(deps[name])])
    return args


def observe(text):
    for name in ('compile', 'compile_warned', 'compile_path', 'compile_path_source_all',
                 'check_path', 'check_and_fix_path', 'why_path_json', 'verify_previews_path_json'):
        text = text.replace('contract::'+name+'(', 'crate::capture::'+name+'(')
    for name, alias in [('contract::edits::check_path_source','check_path_source'),
                        ('contract_syntax::parse_cst','parse_cst'),
                        ('contract_syntax::parse','parse'),
                        ('contract_syntax::measure_edit_geometry','geometry'),
                        ('contract_syntax::fmt::format_canonical','format_canonical')]:
        text = text.replace(name+'(', 'crate::capture::'+alias+'(')
    text = text.replace('let previews = contract::previews_json(&parsed);',
        'let previews = contract::previews_json(&parsed); crate::capture::record("previews_json", &with_assert_preview_app, previews.clone());')
    text = text.replace('let why = contract::why_json(&parsed, "doubled");',
        'let why = contract::why_json(&parsed, "doubled"); crate::capture::record("why_json", &with_assert_preview_app, why.clone());')
    return text


def harvest(args):
    tests = cli/'tests'
    sources = [*sorted((tests/'vnext').glob('*.rs')), tests/'it/llp1259.rs',tests/'it/llp1261.rs']
    for file in sources:
        text = observe(file.read_text())
        if file.name == 'main.rs':
            text = text.replace('../support/core_runner.rs', str(tests/'support/core_runner.rs'))
            text = text.replace('fn text_of<','fn original_text_of<').replace('fn view_id<','fn original_view_id<')
            text += '\nmod capture; mod llp1259; mod llp1261;\n' + Path('oracle/observe.rs').read_text()
            text += extra(tests)
        (work/file.name).write_text(text)
    shutil.copy('oracle/capture.rs', work)
    run('rustc', '--edition=2024', '--test', 'main.rs', *args, '-o', 'collect',
        env=dict(os.environ,CARGO_MANIFEST_DIR=str(cli)))
    path = work/'rows'
    path.write_text('')
    log = work/'harvest.log'
    commands.append('$TMPDIR/collect --test-threads=1')
    with log.open('w') as out:
        p = sp.run([work/'collect','--test-threads=1'],cwd=cli,env=dict(os.environ,CAPTURE=str(path)),
                   stdout=out,stderr=sp.STDOUT)
    statuses = dict(re.findall(r'^test (\S+) \.\.\. (ok|FAILED)',log.read_text(),re.M))
    assert statuses and p.returncode == (101 if 'FAILED' in statuses.values() else 0)
    print('capture:',len(statuses),'tests, failed:',[k for k,v in statuses.items() if v=='FAILED'])
    # Scrub machine-specific roots, test PIDs and nanosecond directories.
    data = path.read_text().replace(str(tree), '$TREE').replace(str(work),'$WORK')
    data = re.sub(r'(exact[-_]llp1223[-_][\w-]*?[-_])\d{3,}',r'\1RUN',data)
    rows = list(map(json.loads,data.splitlines()))
    # read_dir ordering varies between filesystems. Preserve call order
    # everywhere except the two independent directory traversals.
    import itertools
    normalized = []
    for (_,op), group in itertools.groupby(rows,key=lambda r:(r['test'],r['op'])):
        normalized.extend(sorted(group,key=lambda r:r['src']) if op=='parse_cst' else list(group))
    rows = normalized
    assert set(statuses) == {r['test'] for r in rows}
    return rows, statuses


def extra(tests):
    # The unmodified suite stops at three boot errors and a formatting
    # failure. Exercise later compiler inputs independently of that suite.
    s = '#[test]\nfn vnext_after_refusal() {\n'
    for name in ['llp1223_001','main']:
        body = (tests/'vnext'/(name+'.rs')).read_text()
        for var in (['nested_hover','bad_media','diff_hover','with_style_ok','with_style_svg',
                     'bad_with_style'] if name!='main' else ['bad_style']):
            start = body.index('let '+var+' = r#')
            s += body[start:body.index(';\n',start)+1]+'\nlet _=capture::compile('+var+');\n'
    body = (tests/'vnext/llp1223_003.rs').read_text()
    s += body[body.index('let repo_root',body.index('fn llp1223_real_app')):body.index('    // 1. Canonical')]
    s += '''
    for name in ["app","product","parts","helpers"] {
        let p = repo_root.join(format!("apps/shop/{name}.contract"));
        let _ = capture::format_canonical(&std::fs::read_to_string(&p).unwrap());
    }
    for name in ["shop","caltrain","hello","notes"] {
        let path = repo_root.join(format!("apps/{name}/app.contract"));
        let _ = capture::compile_path(&path);
        if matches!(name,"shop"|"caltrain") {
            let _ = capture::verify_previews_path_json(&path,None,None);
        }
    }
    let caltrain_app = repo_root.join("apps/caltrain/app.contract");
    '''
    s += body[body.index('let caltrain_src_stripped'):body.index('    session.set_contract_overlays')]
    s += '''
    capture::record("widget_overlay",&widget_stripped,serde_json::Value::Null);
    let src = caltrain_src_stripped.clone();
    '''
    s += body[body.index('    session.set_contract_overlays'):body.index('    assert_eq!(\n        caltrain_bytes')]
    return s + 'capture::record("session",&src,serde_json::json!({"plan":caltrain_stripped_bytes}));\n}\n'


def stage(rows):
    for path in Path('vendor/base').glob('*.lsrk'):
        shutil.copy(path, work)
    syntax = Path('vendor/contract/syntax')
    src = ['from "text.lsrk" import base_validate, base_scalar',
           'from "radix.lsrk" import base_nibble']
    for file in ['shared', 'lex/grammar_table', 'lex/text', 'lex/lex_raw']:
        original = Path('../../syntax') / (file+'.lsrk')
        copy = syntax / (file+'.lsrk')
        assert original.read_bytes() == copy.read_bytes()
        src.append(copy.read_text())
    src.append(Path('scan.lsrk').read_text())
    src.append(Path('window.lsrk').read_text())
    src.append(Path('oracle/scan_tests.lsrk').read_text())
    src.append(Path('oracle/window_tests.lsrk').read_text())
    for i, row in enumerate(rows):
        data = row['src'].encode()
        raw = row['raw']
        words = struct.pack('<%dI' % len(raw), *raw)
        src.extend([f'pub fn test_cli_vnext_cases_scan_{i}() -> bool:',
                    f'  var words: FixedArray[u32, {max(1,len(raw))}]=fixed_new()',
                    f'  var stack: FixedArray[u32, {len(data)+1}]=fixed_new()',
                    f'  let data={project.lit(data)}',
                    f'  let expect={project.lit(words)}',
                    '  if not cli_vnext_scan(src: data, expected: expect, edit words: words.as_mut_slice(), edit stack: stack.as_mut_slice()): return false',
                    '  return cli_vnext_pages_match(src: data, expected: expect, edit stack: stack.as_mut_slice())'])
    joined = '\n'.join(src)+'\n'
    return joined


def bench():
    for path in Path('vendor/base').glob('*.lsrk'):
        shutil.copy(path,work)
    shutil.copy('fixture.lsrk',work)
    shutil.copy('oracle/bench.rs',work)
    run(laser,'build','fixture.lsrk','--lean','--release','--static-lib','libfixture.a','--emit-abi','abi')
    run('rustc','--edition=2024','-O','bench.rs','-L','.','-lstatic=fixture','-o','bench')
    samples=run('./bench')
    (work/'bench.csv').write_text(samples)
    print(samples)
    memory = {}
    for mode in ['rust','k']:
        pid = os.posix_spawn(str(work/'bench'),['bench',mode],os.environ)
        _,status,usage = os.wait4(pid,0)
        assert status==0
        memory[mode] = usage.ru_maxrss * (1 if platform.system()=='Darwin' else 1024)
    print('Peak process bytes',memory)
    (work/'memory.json').write_text(json.dumps(memory,indent=2)+'\n')


def save(rows):
    # Keep the oracle output available without rustc. Compare regenerated
    # inputs before reusing any of the mutation evidence.
    payload = ''.join(json.dumps(r,separators=(',',':'),sort_keys=True)+'\n' for r in rows).encode()
    dst = Path('oracle/vectors.jsonl.gz')
    digest = hashlib.sha256(payload).hexdigest()
    if not dst.exists(): raise FileNotFoundError(dst)
    if gzip.decompress(dst.read_bytes()) != payload:
        old = list(map(json.loads,gzip.decompress(dst.read_bytes()).splitlines()))
        if old != rows:
            index = next((i for i,(a,b) in enumerate(zip(old,rows)) if a!=b),min(len(old),len(rows)))
            raise ValueError(f'changed Rust vector {index}, check $TMPDIR/rows against {dst}')
    return digest


def main():
    if sys.argv[1:]==['bench']:
        return bench()
    mode = sys.argv[1] if len(sys.argv)>1 else 'full'
    version = run(laser,'--version').strip()
    pin = re.search(r'\bgit=([a-f0-9]{40})\b',version).group(1)
    assert pin == os.environ['K_PIN']
    if mode=='full':
        assert os.environ.get('RUST_TREE') and cli.is_dir()
        args = build()
        rows,statuses = harvest(args)
    else:
        rows = list(map(json.loads,gzip.open('oracle/vectors.jsonl.gz')))
    digest = save(rows)
    project.fixture(work, rows)
    project.repairs(work, rows)
    reports.reports(work,rows)
    unique = {}
    for row in rows:
        if 'src' in row:
            prev=unique.setdefault(row['src'],row)
            assert prev['raw']==row['raw']
    fast = stage([r for r in rows if r['op']=='compile'][:2])
    replay = stage(list(unique.values()))
    (work/'scans.lsrk').write_text(replay)
    scanner = replay.split('pub fn test_cli_vnext_cases_scan_refusals')[0]
    (work/'scanner.lsrk').write_text(scanner)
    if mode=='sweep':
        return mutation_checks(pin, fast, replay, True)
    trees.trees(work,rows)
    checks = verify.verify(run,work,laser,['fixture','repairs','reports','scans','trees'])
    run(laser,'build','scanner.lsrk','--release','--lean','--static-lib','libscanner.a','--emit-abi','abi')
    build_edits()
    mutations = mutation_checks(pin, fast, replay, False)
    if mode=='k-only':
        return publish(dict(laser=pin,version=version,mode=mode,rung1_2=checks,
                            corpus_sha256=digest,mutations=mutations,commands=commands))
    generated = randomized.compare(work, cli, run, args)
    controls = control.controls(work,laser,run,args,scanner)
    actual = integrate.compare(work,tree,root)
    linked = integrate.check_binaries(work,tree,actual)
    selected = {t:('FAILED' if t in v['failures'] else 'ok') for k,v in actual.items()
                if k!='dependent' for t in v['run']}
    assert selected == {t:s for t,s in statuses.items() if not t.startswith('vnext_')}
    print('integrated',[(k,v['passed'],v['failures']) for k,v in actual.items()])
    assert generated['inputs'] >= 1_000_000
    assert not set(statuses[t] for t in statuses if t.startswith('vnext_')) - {'ok'}
    rustc = run('rustc','--version').strip()
    assert rustc.startswith('rustc '+os.environ['RUSTUP_TOOLCHAIN']+' ')
    ev = dict(exact3=os.environ['EXACT3_PIN'],laser=pin,host=platform.platform(),
              rustc=rustc,version=version,rung1_2=checks,
              corpus=dict(sha256=digest,observations=len(rows),unique_sources=len(unique),
                          operations=dict(Counter(r['op'] for r in rows))),
              generator=generated,mutations=mutations,adapter_controls=controls,
              integration=dict(scope='raw scanner only',stock_matches_adapter=True,linked=linked,suites=actual),
              rung3=False,commands=commands)
    publish(ev)


def build_edits():
    # Export the unchanged implementation in a scratch-only ABI build.
    body = Path('repairs.lsrk').read_text()
    assert body.count('fn cli_vnext_apply(')==1
    (work/'edits.lsrk').write_text(body.replace('fn cli_vnext_apply(', '@export_abi\npub fn cli_vnext_apply('))
    run(laser,'build','edits.lsrk','--release','--lean','--static-lib','libedits.a','--emit-abi','abi')


def publish(ev):
    dst = work/'evidence.json'
    dst.write_text(json.dumps(ev,indent=2)+'\n')
    print('Evidence written to',dst)


def mutation_checks(pin, fast, replay, refresh):
    with open('mutation-survivors.tsv') as ledger:
        allowed = {(r['file'],r['line'],r['was'],r['became'])
                   for r in csv.DictReader(ledger,delimiter='\t') if r['equivalence']}
    observed = set()
    mutations = {}
    for source in ['fixture','repairs','scan','window']:
        if source in ('scan','window'):
            program,short = replay,fast
        else:
            program = (work/(source+'.lsrk')).read_text()
            short = program
        records,receipt = sweep.sweep(work,source,program,short,pin,refresh)
        observed.update((r['file'],r['line'],r['was'],r['became'])
                        for r in records if r['result']=='SURVIVED')
        survivors = [r['line'] for r in records if r['result']=='SURVIVED']
        mutations[source] = dict(pin=pin,ledger_sha256=receipt,total=len(records),refused=len(records)-len(survivors),survivors=survivors)
    print('mutation counts',[(name,r['refused'],r['total']) for name,r in mutations.items()])
    assert observed == allowed, (observed,allowed)
    return mutations


if __name__ == '__main__':
    main()

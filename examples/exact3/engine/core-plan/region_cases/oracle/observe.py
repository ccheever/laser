"""Observe copies of the actual cases and keep their assertions active."""
from collections import Counter
import gzip
import hashlib
import json
import os
from pathlib import Path
import re
import shutil

HERE = Path(__file__).resolve().parent
GROUPS = ('expressions','row_slots','regions','nan_bits','traps')
NAMES = re.compile(r'#\[test\]\s*fn (\w+)\(\) \{')


def inventory(rust):
    root = rust/'engine/core-plan'
    names = {group:NAMES.findall((root/'tests'/(group+'.rs')).read_text()) for group in GROUPS}
    names['unit'] = ['tests::'+name for name in NAMES.findall((root/'src/tests.rs').read_text())]
    assert all(names.values())
    return names


def observe(root, group):
    file = root/'src/tests.rs' if group=='unit' else root/'tests'/(group+'.rs')
    text = file.read_text().replace('//!','//')
    text = NAMES.sub(lambda m: m[0]+'\n    println!("@case\\t'+group+'\\t'+m[1]+'");',text)
    if group == 'traps':
        # Preserve the original, possibly substituted dispatch and fault byte.
        # Printing every node of the repeated shared tree expands 2^23 leaves.
        start = '    exact_core_eval::lower(code)'
        assert text.count(start)==1
        text = text.replace(start, '''    let observed = exact_core_eval::lower(code)''')
        text = text.replace('.and_then(|mut steps| {', '.and_then(|mut steps| { super::steps_observed(code, &steps);')
        stop = '\n}\n\nfn plan()'
        assert text.count(stop)==1
        text = text.replace(stop, ''';
    let shown_input = |v: &Value| match v {
        Value::Number(n) => format!("number {:016x}", n.to_bits()),
        Value::List(xs) if xs.len() == 2 && matches!(&xs[0], Value::List(_)) => {
            let mut depth = 0;
            let mut node = v;
            while let Value::List(pair) = node {
                std::assert_eq!(pair.len(), 2);
                node = &pair[0];
                depth += 1;
            }
            format!("repeated pair depth {depth} of {node:?}")
        }
        v => format!("{v:?}"),
    };
    let args: Vec<_> = params.iter().map(shown_input).collect();
    let frames: Vec<_> = frames.iter().map(|f| &f.item).collect();
    let reply = match &observed {
        Ok(Value::Number(n)) if n.is_nan() => "NaN".to_owned(),
        _ => shown(&observed),
    };
    println!("@eval\\t{code:?}\\t{args:?}\\t{frames:?}\\t{stand_in:?}\\t{reply}");
    observed''' + stop)
    else:
        text = text.replace('contract::compile(', 'observe_compile!(')
        text = '''macro_rules! observe_compile {
            ($src:expr $(,)?) => {{
                let source: &str = $src;
                println!("@source\\t{:?}", source);
                let result = contract::compile(source);
                if let Ok(ref plan) = result { super::input(plan); }
                result
            }}
        }
''' + text
        if group == 'row_slots':
            text = text.replace('    let mut s = match boot(','''    super::input(p);
    println!("@presses\\t{presses}");
    let mut s = match boot(''')
            text = text.replace('return (unbooted(refusal), None);',
                                'println!("@refused\\t{refusal}"); return (unbooted(refusal), None);')
            text = text.replace('    (outcome, kept)', '''    println!("@outcome\\t{outcome:?}\\t{kept:?}");
    (outcome, kept)''')
        if group == 'regions':
            text = text.replace('use exact_core_link::{admit, boot};','use exact_core_link::boot;')
            text += '''
fn admit(p: &Plan) -> Result<exact_core_plan::Admission, String> {
    super::input(p);
    let answer = exact_core_link::admit(p);
    match &answer {
        Ok(a) => println!("@admit\\t{:?}\\t{:?}", a.used, a.missing),
        Err(e) => println!("@error\\t{e:?}"),
    }
    answer
}
'''
    if group=='unit':
        helpers = (HERE/'observer.rs').read_text().replace('macro_rules! assert','macro_rules! observed_assert')
        text = re.sub(r'(?<![:\w])assert(_eq)?!', r'observed_assert\1!', text)
        text = (helpers+text.replace('super::input(plan)', 'input(plan)')).replace(
            'contract::compile_path(&path).unwrap()',
            '{ let p = contract::compile_path(&path).unwrap(); input(&p); p }')
    return text


def prepare(work, rust):
    target = work/'observer'
    target.mkdir(exist_ok=True)
    root = rust/'engine/core-plan'
    if not (target/'fixtures').exists():
        (target/'fixtures').symlink_to(root/'tests/fixtures',target_is_directory=True)
    main = (HERE/'observer.rs').read_text()
    for group in GROUPS:
        main += f'\nmod {group};\n'
        (target/(group+'.rs')).write_text(observe(root,group))
    (target/'main.rs').write_text(main)
    return target


def summarize(logs, directory, names):
    counts = {}
    hashes = {}
    current = None
    bodies = {}
    path = directory/'observations.gz'
    with path.open('wb') as out, gzip.GzipFile(filename='',fileobj=out,mode='wb',mtime=0,compresslevel=3) as stream:
        for log in logs:
            with log.open('rb') as source:
                for line in source:
                    if b'@case\t' in line[:256]:
                        _, group, name = line[line.index(b'@case'):].decode().strip().split('\t')
                        current = group+'::'+name
                        assert current not in counts
                        counts[current] = Counter()
                        hashes[current] = hashlib.sha256()
                        stream.write(f'@case\t{current}\n'.encode())
                    elif line.startswith(b'@') and not line.startswith(b'@returned '):
                        if line.startswith(b'@steps\t'):
                            _,code,steps = line.rstrip(b'\n').split(b'\t')
                            if code in bodies:
                                assert bodies[code]==steps
                                counts[current]['repeated_steps']+=1
                                continue
                            bodies[code]=steps
                        counts[current][line.partition(b'\t')[0][1:].decode()] += 1
                        hashes[current].update(line)
                        stream.write(line)
    expected = {group+'::'+name.split('::')[-1] for group in names for name in names[group]}
    assert set(counts)==expected, expected.symmetric_difference(counts)
    assert all(c['eq']+c['assert'] for c in counts.values())
    assert sum(c['presses'] for c in counts.values())==287
    assert bodies
    with (directory/'steps.tsv').open('wb') as output:
        for code,steps in sorted(bodies.items()):
            output.write(code+b'\t'+steps+b'\n')
    return {key:dict(counts[key],sha256=hashes[key].hexdigest()) for key in sorted(counts)}


def shadow(directory, tree):
    # Keep private unit tests in their original module. Relative include paths,
    # including paths to sibling crates, resolve within the borrowed workspace.
    scratch = directory/'shadow'
    root = tree/'engine/core-plan'
    for source in [tree, tree/'engine',root]:
        here = scratch/source.relative_to(tree)
        here.mkdir(parents=True)
        for item in source.iterdir():
            if item in (tree/'engine',root,root/'src') or item.name in ('.git','target'):
                continue
            (here/item.name).symlink_to(item,target_is_directory=item.is_dir())
    src = scratch/'engine/core-plan/src'
    shutil.copytree(root/'src',src)
    (src/'tests.rs').write_text(observe(root,'unit'))
    return src/'lib.rs'


def dependencies(run,tree,env):
    data = run(2,'cargo','test','--offline','--locked','--no-run','-p','exact-core-cost',
               '-p','exact-core-plan','--message-format=json-render-diagnostics',cwd=tree,env=env)
    parts = [json.loads(line) for line in data.splitlines() if line.startswith('{')]
    flags = []
    files = [Path(f) for d in parts for f in d.get('filenames',[]) if f.endswith(('.rlib','.so','.dylib'))]
    out, = [d['out_dir'] for d in parts if d.get('reason')=='build-script-executed'
            and '#exact-core-plan@' in d['package_id']]
    for name in ('contract exact_core exact_core_link exact_core_plan exact_core_eval exact_plan exact_schema '
                 'exact_core_data exact_core_fetch exact_core_layout exact_core_regions exact_kernel_style '
                 'exact_motion exact_num exact_scene serde_json').split():
        candidates = [p for p in files if re.fullmatch('lib'+name+r'(-[a-f0-9]+)?\.rlib',p.name)]
        if len(candidates)>1:
            # Exclude build-script copies when Cargo assigns them a different profile.
            linked = {Path(f) for d in parts if d.get('profile',{}).get('debug_assertions')
                      for f in d.get('filenames',[])}
            candidates = [p for p in candidates if p in linked]
        if len(candidates)!=1:
            raise ValueError((name,candidates))
        flags.extend(['--extern',f'{name}={candidates[0]}'])
    flags.extend(sorted({f'-Ldependency={f.parent}' for f in files}))
    if 'REGIONS_RLIB' in env:
        flags.append('-Ldependency='+str(Path(env['REGIONS_RLIB']).parent))
    return out,flags


def capture(run,work,tree,env,side,rows):
    directory = work/side
    directory.mkdir()
    names = inventory(tree)
    out,flags = dependencies(run,tree,env)
    root = tree/'engine/core-plan'
    env = dict(env, OUT_DIR=out, CARGO_MANIFEST_DIR=str(root))
    target = prepare(directory,tree)
    lib = shadow(directory,tree)
    logs = []
    import subprocess
    for module,src in [('cases',target/'main.rs'),('unit',lib)]:
        extra = []
        if module=='unit' and 'SESSION_ABI' in env:
            for key,name in [('INDEX','cpindex'),('SESSION','session'),('LIVE','live'),
                             ('TIMER','timer'),('CP_CATALOGUE','catalogue')]:
                extra.extend(['-Lnative='+env[key+'_ABI'],'-lstatic='+name])
        run(2,'rustc','--test','--edition=2021',*flags,*extra,src,'-o',module,cwd=directory,env=env)
        cmd = ['./'+module,'--test-threads=1','--nocapture']
        if module=='unit':
            cmd+=['--exact',*names['unit']]
        log = directory/(module+'.log')
        logs.append(log)
        with log.open('w') as stream:
            status = subprocess.call(cmd,cwd=directory,env=env,stdout=stream,stderr=subprocess.STDOUT)
        rows.append(dict(side=side,command=' '.join(cmd),exit=status))
        if status:
            raise RuntimeError(f'{side} {module} observers failed')
    return summarize(logs,directory,names)

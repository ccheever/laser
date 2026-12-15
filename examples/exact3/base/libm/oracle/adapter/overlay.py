"""Use a scratch copy. Change only public bodies, preserving all Rust tests."""
import json, os, re, shutil
from pathlib import Path


def package(run):
    meta = json.loads(run('cargo','metadata','--format-version=1','--manifest-path',
                          'oracle/Cargo.toml','--offline','--locked',structured=True))
    return Path(next(p['manifest_path'] for p in meta['packages']
                     if p['name']=='libm' and p['version']=='0.2.16')).parent


def overlay(run, work, rows, names, signature, capture):
    src = package(run)
    dest = work/('capture' if capture else 'adapter')
    dest.mkdir()
    for p in ('build.rs','configure.rs','Cargo.lock','Cargo.toml'):
        shutil.copyfile(src/p,dest/p)
    shutil.copytree(src/'src',dest/'src')
    # Only cfg(assert_no_panic) uses this optional dev dependency. Neither
    # the upstream default tests nor the K adapter sets that cfg.
    manifest = dest/'Cargo.toml'
    text, n = re.subn(r'(?m)^\[dev-dependencies\.no-panic\]\nversion = "0\.1\.35"\n',
                      '', manifest.read_text())
    assert n == 1
    manifest.write_text(text)
    run('cargo','generate-lockfile','--manifest-path',manifest,'--offline')
    assert 'registry+' not in (dest/'Cargo.lock').read_text()
    lib = dest/'src/lib.rs'
    with lib.open('a') as fh:
        if capture:
            fh.write('\n#[cfg(test)] extern crate std;\n')
        else:
            fh.write('\nmod scalar {include!(env!("BINDINGS"));}\n')
            fh.write('#[link(name="scalar",kind="static")] extern "C" {}\n')
    for i,row in enumerate(rows):
        if not row['rust_path'].startswith('libm::'):
            continue
        name = names[i]
        f,labels,w = signature(i)
        path = dest/row['notes'].split()[0]
        text = path.read_text()
        match = re.search(r'pub fn '+name+r'\((.*?)\) -> [^{]+\{',text)
        args = re.findall(r'(\w+): f(?:64|32)',match[1])
        if f=='sincos':labels=labels[:1]
        assert args==labels,(name,args,labels)
        words = [a+'.to_bits()' for a in args]
        start = match.end()
        if capture:
            fmt=' '.join(['{}']*len(words))
            body='\n    #[cfg(test)] crate::std::println!("INPUT '+name+' '+fmt+'",'+','.join(words)+');'
            text=text[:start]+body+text[start:]
        else:
            end=text.index('\n}',start)
            def call(extra=''):
                return f'f{w}::from_bits(crate::scalar::base_{name}('+','.join(words)+extra+').unwrap())'
            body=call() if f!='sincos' else '('+call(',false')+','+call(',true')+')'
            text=text[:start]+'\n    '+body+text[end:]
        path.write_text(text)
    return dest


def test(run, dest, capture):
    env = dict(os.environ)
    if capture:
        env['CARGO_TARGET_DIR']=str(dest.parent/'capture-target')
    env['RUSTFLAGS']='-Lnative='+str(dest.parent)
    output=run('cargo','test','--manifest-path',dest/'Cargo.toml','--offline','--locked',
               '--lib','--','--nocapture','--test-threads=1',env=env)
    (dest/'result.log').write_text(output)
    count=int(re.search(r'test result: ok. (\d+) passed',output)[1])
    docs=run('cargo','test','--manifest-path',dest/'Cargo.toml','--offline','--locked',
             '--doc',env=env)
    if capture:
        matches=re.findall(r'INPUT (\w+) ([0-9 ]+)',output)
        assert matches
        data=dest.parent/'harvest.txt'
        data.write_text(''.join(n+' '+a+'\n' for n,a in matches))
        os.environ['HARVEST']=str(data)
        return dict(tests=count,doctests=passed(docs),calls=len(matches))
    return count, passed(docs)


def passed(output):
    groups = re.findall(r'test result: ok. (\d+) passed',output)
    total = sum(map(int,groups))
    assert total, output[-500:]
    return total


def dependent(run, work, tree):
    d=work/'dependent'
    d.mkdir()
    for crate in ['color','num']:
        shutil.copytree(tree/crate,d/crate)
    (d/'Cargo.toml').write_text("""[workspace]
members = ["color","num"]
resolver = "2"
[workspace.package]
edition = "2021"
version = "0.1.0"
license = "MIT"
[patch.crates-io]
libm = { path = "../adapter" }
""")
    run('cargo','generate-lockfile','--offline','--manifest-path',d/'Cargo.toml')
    assert 'registry+' not in (d/'Cargo.lock').read_text()
    output=run('cargo','test','--manifest-path',d/'Cargo.toml','--offline','--locked',
               '-p','exact-color',env=dict(os.environ,RUSTFLAGS='-Lnative='+str(work)))
    (d/'result.log').write_text(output)
    return passed(output)


def routes(run, work, dest, tests, tags, laser, source):
    """Relink the same public adapter against K returning distinct finite words.

    Test every input, then seed the all-Rust bypass in a disposable copy.
    A build error, panic or missing test cannot count as a bypass refusal.
    """
    marker = work/'marker'
    marker.mkdir()
    code = []
    for name, tag in tags.items():
        header = re.search(r'^pub fn base_'+name+r'\(.*\) -> u(?:32|64):$',source,re.M)[0]
        code.extend(['@export_abi', header])
        if name.startswith('sincos'):
            code.append(f'\tif cosine: return {tag+1}')
        code.append(f'\treturn {tag}')
    k = marker/'marker.lsrk'
    k.write_text('\n'.join(code)+'\n')
    run(laser,'build',k,'--release','--lean','--emit-abi',marker)
    run('clang','-ffp-contract=off','-fno-fast-math','-O3','-c',marker/'marker.c',
        '-o',marker/'marker.o')
    run('ar','rcs',marker/'libscalar.a',marker/'marker.o')
    env = dict(os.environ,RUSTFLAGS='-Lnative='+str(marker))
    (dest/'tests/routes.rs').write_text(''.join(tests))
    with (dest/'Cargo.toml').open('a') as fh:
        fh.write('\n[[test]]\nname="routes"\npath="tests/routes.rs"\n')

    def check(path, bypass):
        # Same package name, version and relative paths. Cargo can reuse
        # the previous executable when restored files have older mtimes.
        output = run('cargo','test','--manifest-path',path/'Cargo.toml','--offline','--locked',
                     '--target-dir',work/(path.name+'-target'),'--test','routes','--',
                     '--test-threads=1',env=env,fail=bypass)
        (path/'routes.log').write_text(output)
        result = 'FAILED' if bypass else 'ok'
        seen = set(re.findall(r'^test route_(\w+) \.\.\. '+result+r'$',output,re.M))
        assert seen==set(tags), (result, set(tags)-seen)
        if bypass:
            failures = set(re.findall(r'missing K result: (\w+)',output))
            assert failures==seen, seen-failures
        return len(seen)

    linked = check(dest,False)
    # Restore the original Rust bodies, keeping the identical tests, linker
    # settings and inputs. No arithmetic from this copy counts toward K.
    bypass = work/'bypass'
    shutil.copytree(dest,bypass,ignore=shutil.ignore_patterns('*.log'))
    original = package(run)
    shutil.copytree(original/'src',bypass/'src',dirs_exist_ok=True)
    rejected = check(bypass,True)
    return dict(linked=linked, rust_bypass_refused=rejected)


def public_calls(run, dest, work, names, rows, signature, laser, source):
    """Run *every* replaced public body, even those with no upstream test."""
    tests=[]
    routing=[]
    tags={}
    calls=0
    for i,row in enumerate(rows):
        if not row['rust_path'].startswith('libm::'):
            continue
        f,labels,w=signature(i)
        name=names[i]
        inputs=work/(name+'.txt')
        if not inputs.exists():
            inputs.write_text(run(work/'driver','vectors',name))
        params=[f'f{w}::from_bits(words[{k}] as u{w})' for k in range(len(labels))]
        if f=='sincos':params.pop()
        body='libm::'+name+'('+','.join(params)+')'
        if f=='sincos':
            body='{let (s,c)='+body+'; if words[1]&1==0 {s} else {c}}'
        count=len(inputs.read_text().splitlines())
        assert count, name
        calls+=count
        tag=(0x3f800000 if w==32 else 0x3ff0000000000000)+2*(i+1)
        tags[name]=tag
        expected=str(tag)+(' + (words[1] & 1)' if f=='sincos' else '')
        routing.append(f"""
#[test]
fn route_{name}() {{
    for line in include_str!("../../{name}.txt").lines() {{
        let words: Vec<u64> = line.split_whitespace().map(|s|s.parse().unwrap()).collect();
        let got = {body};
        assert_eq!(got.to_bits() as u64, {expected}, "missing K result: {name}");
    }}
}}
""")
        tests.append(f'''
#[test]
fn replay_{name}() {{
    for line in include_str!("../../{name}.txt").lines() {{
        let words: Vec<u64> = line.split_whitespace().map(|s|s.parse().unwrap()).collect();
        let got = {body};
        let want = f{w}::from_bits(words[3] as u{w});
        assert!(got.to_bits() == want.to_bits() || (got.is_nan() && want.is_nan()), "{{line}}");
    }}
}}
''')
    (dest/'tests').mkdir()
    (dest/'tests/public.rs').write_text(''.join(tests))
    with (dest/'Cargo.toml').open('a') as fh:
        fh.write('\n[[test]]\nname="public"\npath="tests/public.rs"\n')
    env=dict(os.environ,RUSTFLAGS='-Lnative='+str(work))
    output=run('cargo','test','--manifest-path',dest/'Cargo.toml','--offline','--locked',
               '--test','public',env=env)
    (dest/'public.log').write_text(output)
    assert f'test result: ok. {len(tests)} passed' in output
    checked=routes(run,work,dest,routing,tags,laser,source)
    return dict(entries=len(tests),calls=calls,**checked)


def game(run, work, tree):
    """The game crate's own sqrt tests compare hardware with libm::sqrtf."""
    d = work/'game'
    d.mkdir()
    shutil.copytree(tree/'game/math', d/'math')
    data = json.dumps(str((tree/'game/data').resolve()))
    (d/'Cargo.toml').write_text(f"""[workspace]
members = ["math"]
resolver = "2"
[workspace.package]
edition = "2021"
version = "0.1.0"
license = "MIT"
[workspace.dependencies]
exact-game-data = {{ path = {data} }}
libm = {{ path = "../adapter" }}
[profile.dev]
opt-level = 1
""")
    run('cargo','generate-lockfile','--offline','--manifest-path',d/'Cargo.toml')
    assert 'registry+' not in (d/'Cargo.lock').read_text()
    output = run('cargo','test','--manifest-path',d/'Cargo.toml','--offline','--locked',
                 '-p','exact-game-math',env=dict(os.environ,RUSTFLAGS='-Lnative='+str(work)))
    (d/'result.log').write_text(output)
    assert 'sqrt_edges_and_seeded_million ... ok' in output
    return passed(output)


def exhaustive_sqrt(run, work):
    d = work/'game'
    output = run('cargo','test','--manifest-path',d/'Cargo.toml','--offline','--locked',
                 '--release','-p','exact-game-math','--test','bits','--',
                 '--ignored','--exact','sqrt_all_bit_patterns',
                 env=dict(os.environ,RUSTFLAGS='-Lnative='+str(work)))
    (d/'exhaustive.log').write_text(output)
    assert 'sqrt_all_bit_patterns ... ok' in output
    return 1 << 32

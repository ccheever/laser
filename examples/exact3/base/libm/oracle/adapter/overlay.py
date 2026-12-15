"""Use a scratch copy. Change only public bodies, preserving all Rust tests."""
import json, os, re, shutil
from pathlib import Path


def package(run):
    meta = json.loads(run('cargo','metadata','--format-version=1','--manifest-path',
                          'oracle/Cargo.toml','--offline','--locked'))
    return Path(next(p['manifest_path'] for p in meta['packages']
                     if p['name']=='libm' and p['version']=='0.2.16')).parent


def overlay(run, work, rows, names, signature, capture):
    src = package(run)
    dest = work/('capture' if capture else 'adapter')
    dest.mkdir()
    for p in ('build.rs','configure.rs','Cargo.lock','Cargo.toml'):
        shutil.copyfile(src/p,dest/p)
    shutil.copytree(src/'src',dest/'src')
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
    if 'LIBM_TEST_HOME' in env:
        env['CARGO_HOME']=env['LIBM_TEST_HOME']
    env['RUSTFLAGS']='-Lnative='+str(dest.parent)
    output=run('cargo','test','--manifest-path',dest/'Cargo.toml','--offline','--locked',
               '--lib','--','--nocapture','--test-threads=1',env=env)
    (dest/'result.log').write_text(output)
    count=int(re.search(r'test result: ok. (\d+) passed',output)[1])
    if capture:
        matches=re.findall(r'INPUT (\w+) ([0-9 ]+)',output)
        assert matches
        data=dest.parent/'harvest.txt'
        data.write_text(''.join(n+' '+a+'\n' for n,a in matches))
        os.environ['HARVEST']=str(data)
        return dict(tests=count,calls=len(matches))
    return count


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
    return sum(map(int,re.findall(r'test result: ok. (\d+) passed',output)))

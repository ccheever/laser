import os, shutil, pathlib, subprocess, json

P=pathlib.Path
tree=P(os.environ['RUST_TREE']) if os.environ.get('RUST_TREE') else None
base=P(os.environ.get('PW_WORK', P(os.environ['CARGO_TARGET_DIR']).parent/'pw'))
overlay=base/'tree'
crate=overlay/'engine/partition-writer'
capture=base/'capture'

def reset():
    if not overlay.exists():
        shutil.copytree(tree,overlay,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    (crate/'build.rs').unlink(missing_ok=True)
    shutil.copytree(tree/'engine/partition-writer',crate,dirs_exist_ok=True)
    (crate/'src/lib.rs').touch()
    (crate/'examples/device_worker.rs').touch()

stock_cmd='cargo test --locked --offline --release -p exact-partition-writer --lib -- --include-ignored --test-threads=2'

def copy_capture(previous):
    """The Rust-only capture is independent of the installed K compiler."""
    old=P(previous)
    assert old.resolve()!=base.resolve()
    text=(old/'stock.log').read_text()
    assert 'test result: ok. 230 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;' in text
    assert (old/'tree/Cargo.lock').read_bytes()==(tree/'Cargo.lock').read_bytes()
    for f in (tree/'engine/partition-writer').rglob('*.rs'):
        if f.name.endswith('tests.rs') or f.parent.name=='tests':
            assert f.read_bytes()==(old/'tree'/f.relative_to(tree)).read_bytes()
    capture.mkdir(exist_ok=True)
    for group in P('oracle').glob('*.jsonl'):
        shutil.copyfile(old/'capture'/group.stem,capture/group.stem)
    shutil.copyfile(old/'stock.log',base/'stock.log')
    return stock_cmd

def observe():
    reset()
    if capture.exists():shutil.rmtree(capture)
    capture.mkdir()
    for f,addition in [('lib','record'),('paged/load','capture')]:
        path=crate/f'src/{f}.rs'
        path.write_text(path.read_text()+'\n'+P(f'oracle/{addition}.rs').read_text())
    path=crate/'src/paged.rs'
    path.write_text(path.read_text().replace('load::advance(recovered, &input, self.live, self.admit_seed)','load::observe(recovered, &input, self.live, self.admit_seed)'))
    for file,harness,methods in [('lib','trace',['post','step']),('paged','door',['answer']),('worker','queue',['place','replace_slot','stop'])]:
        path=crate/f'src/{file}.rs'
        code=path.read_text()
        for method in methods:code=code.replace('fn '+method+'(&mut self', 'fn original_'+method+'(&mut self',1)
        path.write_text(code+'\n'+P(f'oracle/{harness}.rs').read_text())
    from instrument import instrument
    instrument(crate/'src')
    os.environ['PW_CAPTURE']=str(capture)
    cmd=stock_cmd
    with (base/'stock.log').open('w') as log:
        subprocess.run(cmd.split(),cwd=overlay,check=True,stdout=log,stderr=subprocess.STDOUT)
    return cmd

def vectors(group):
    with (capture/group).open() as stream:
        rows=sorted({tuple(json.loads(x)) for x in stream})
    return ''.join(json.dumps(x,separators=(',',':'))+'\n' for x in rows)

if __name__=='__main__':observe()

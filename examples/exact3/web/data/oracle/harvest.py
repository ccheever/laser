from pathlib import Path
import os,shutil,subprocess


def prepare(work, rust):
    tree=work/'linked'
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    for path in ['web/Cargo.toml','web/build.rs','web/src/lib.rs']+['web/src/'+p.name for p in (rust/'web/src').glob('app_data*.rs')]:
        if (rust/path).read_bytes()!=(tree/path).read_bytes():
            shutil.copyfile(rust/path,tree/path)
    return tree


def cases(rust):
    tests=(rust/'web/src/app_data_tests.rs').read_text()
    stream=tests.split('const STREAM_AND_PAGES: &str = r#"')[1].split('"#;')[0]
    page=tests.split('let source = r#"type Page')[1].split('"#;')[0]
    page='type Page'+page
    varying=page.replace('    when !pending(title) && !failed(title)\n','').replace('localTitle()', 'localTitle(hasMore(feed))').replace('catalog(cursor)','catalog(some("fixed"))').replace('page => page.token','page => some("next")')
    station='type Departure'+tests.split('let source = r#"type Departure')[1].split('"#;')[0]
    yield from [stream,page,varying,station]
    yield 'component App:\n  view:\n    text "Demo"\n'
    for declaration in ['resource x = compute("abc") as shape number',
                        'state key = "abc"\n  resource x = compute(key) as shape number',
                        'state key = "abc"\n  resource x = compute(key) as shape number\n  action change:\n    key = "z"',
                        'resource x = compute("abc") as shape number\n  action change:\n    refresh x',
                        'resource x = compute("abc") as shape number\n  resource y = other(x) as shape number']:
        yield 'component App:\n  '+declaration+'\n  view:\n    text x.toString()\n'


def harvest(work,rust):
    tree=prepare(work,rust)
    root=tree/'web/src'
    (root/'cases.txt').write_text('\n---\n'.join(cases(rust)))
    with (root/'app_data_esm.rs').open('a') as f:
        f.write('\n'+Path('oracle/esm.rs').read_text())
        f.write('\n'+Path('oracle/extra.rs').read_text())
    with (root/'app_data_rust_plan.rs').open('a') as f:
        for p in ('adapter/rows.rs','harvest.rs'):
            f.write('\n'+Path('oracle',p).read_text())
    return tree


if __name__=='__main__':
    work=Path(os.environ['CARGO_TARGET_DIR'])/'webdata'
    tree=harvest(work,Path(os.environ['RUST_TREE']))
    subprocess.run(['cargo','test','--offline','--locked','-p','exact-static-web','--lib','web_data_oracle'],cwd=tree,env=dict(os.environ,WEB_OUTPUT=str(work/'entry.jsonl')),check=True)

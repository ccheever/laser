"""Check original and mixed reader projection on real scene records."""
from pathlib import Path
from adapter.install import replace
from adapter.readers import project
import shutil,json,os

def compare(run,tree,root):
    # The desktop scene schema lacks the native WebViewSource table.
    # Build just the pinned scene library with the reader's schema.
    previous=os.environ.get('CARGO_ENCODED_RUSTFLAGS')
    os.environ['CARGO_ENCODED_RUSTFLAGS']=((previous+'\x1f') if previous else '')+'--cfg\x1fexact_native'
    try:
        data=run('cargo','build','--offline','--locked','--message-format=json','-p','exact-scene',cwd=tree)
    finally:
        if previous is None: del os.environ['CARGO_ENCODED_RUSTFLAGS']
        else: os.environ['CARGO_ENCODED_RUSTFLAGS']=previous
    artifacts=[(item['target']['name'],path) for item in map(json.loads,data.splitlines())
               if item.get('reason')=='compiler-artifact' for path in item['filenames']
               if path.endswith(('.rlib','.dylib','.so'))]
    flags=['-Ldependency='+p for p in sorted({str(Path(f).parent) for _,f in artifacts})]
    libs=dict(artifacts)
    worker=(tree/'apple/inputs/worker_mac.rs').read_text()
    start=worker.index('    #[derive(Clone)]\n    struct Document')
    stock=worker[start:worker.index('    pub(crate) struct ReaderSize',start)]
    (root/'stock_reader.rs').write_text(stock)
    lookup=Path('oracle/adapter/worker_mac.inc').read_text().split('// @lookup\n')[1].split('// @')[0]
    (root/'mixed_reader.rs').write_text(replace(project(stock),'lookup',lookup))
    shutil.copyfile('oracle/adapter/tables.rs',root/'tables_adapter.rs')
    shutil.copyfile('oracle/readers.rs',root/'readers.rs')
    run('rustc','--edition=2021','-O',root/'readers.rs',*flags,'-L',root,'-lstatic=inputs',
        '--extern','exact_scene='+libs['exact_scene'],'-o',root/'readers')
    count=int(run(root/'readers'))
    assert count==100000
    return count

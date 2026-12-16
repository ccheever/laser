"""Exercise the actual row consumer across imports as well as in the lead join."""
import json,shutil
from pathlib import Path
import headers

def check(tmp,laser,run,report):
    root=tmp/'row-import'
    root.mkdir(exist_ok=True)
    shutil.copy('../types.lsrk',root)
    state=Path('../state/support/prerequisites.lsrk').read_text()
    utf=state[state.index('const CE_BAD:'):state.index('// A pair sorts')]
    support='\n'.join([utf,headers.base(),Path('support/headers.lsrk').read_text(),Path('kept.lsrk').read_text()])
    (root/'header_rows.lsrk').write_text(Path('header_rows.lsrk').read_text()+'\n'+support)
    # Update 7 accepts the production local array of imported rows.
    (root/'header_batch.lsrk').write_text(Path('header_batch.lsrk').read_text()+'\n'+Path('oracle/headers_tests.lsrk').read_text())
    suite=json.loads(run(laser,'test','header_batch.lsrk','--json',cwd=root))
    entry,=suite['entries']
    assert suite['ok'] and not suite['entry_errors'] and suite['passed'] and entry['status']=='complete'
    assert entry['path']=='header_batch.lsrk' and all(t['status']=='passed' for t in entry['tests'])
    report['imported_headers']=suite['passed']
    imports=Path('header_batch.lsrk').read_text().split('\n\n',1)[0]
    (root/'client.lsrk').write_text(imports+'''

@export_abi
pub fn ce_data_client(raw: Slice[u8], rows: Slice[CeSpan], edit saved: Slice[u64]) -> u32:
\treturn ce_data_header_spans(raw:,rows:,n: rows.len,edit saved:)
''')
    (root/'rows.rs').write_text('''mod k {include!("abi/client.rs");}
use k::CeSpan;
fn main() {
    let rows=[CeSpan{first:0,count:4},CeSpan{first:4,count:1}];
    let mut saved=[0;2];
    assert_eq!(k::ce_data_client(b"ETaga",&rows,&mut saved).unwrap(),0);
    assert_eq!(saved,[(4u64<<32)|5,0]);
    assert_eq!(k::ce_data_client(b"Vary*",&rows,&mut saved).unwrap(),1);
    assert_eq!(saved,[(4u64<<32)|5,0]);
}
''')
    b=json.loads(run(laser,'build','client.lsrk','--release','--lean','--static-lib','librows.a',
                     '--emit-abi','abi','--target=native64','--json',cwd=root))
    assert b['modules']==3
    run('rustc','--edition=2021','-O','rows.rs','-L','.','-lstatic=rows','-o','rows',cwd=root)
    run('./rows',cwd=root)
    report['row_import']=dict(modules=b['modules'],approved=b['lean_approved'],residual=b['lean_total']-b['lean_approved'])
    shutil.copy('header_batch.lsrk',root)
    results=report['header_batch']={}
    for target,flags in [('native64',['--static-lib','libbatch.a']),('wasm32',['-o','batch.wasm'])]:
        b=json.loads(run(laser,'build','header_batch.lsrk','--release','--lean','--target='+target,*flags,'--json',cwd=root))
        if target=='native64': assert b['modules']==3
        else: assert b['module']=='header_batch'
        results[target]=dict(approved=b['lean_approved'],residual=b['lean_total']-b['lean_approved'])
    tests=Path('oracle/headers_tests.lsrk').read_text().replace('pub fn test_', '@export_abi\npub fn test_')
    (root/'sibling.lsrk').write_text(imports+'\nfrom "header_batch.lsrk" import ce_data_headers\n\n'+tests)
    suite=json.loads(run(laser,'test','sibling.lsrk','--json',cwd=root))
    entry,=suite['entries']
    assert suite['ok'] and not suite['entry_errors'] and len(suite['arms'])==3
    assert entry['status']=='complete' and all(t['status']=='passed' for t in entry['tests'])
    run(laser,'build','sibling.lsrk','--lean','--release','--target=wasm32','-o','sibling.wasm',cwd=root)
    results['wasm_tests']=int(run('node',Path('../oracle/wasm_test.js').resolve(),'sibling.wasm',cwd=root))
    results['passed']=suite['passed']
    assert results['wasm_tests']==results['passed']==report['imported_headers']==3

def shared(tmp,laser,run,report,program):
    root=tmp/'shared-import'
    root.mkdir(exist_ok=True)
    shutil.copy('../types.lsrk',root)
    for name in ('conditional','loans','services','journal_store','facts_update'):
        shutil.copy(Path('../shared',name+'.lsrk'),root)
    state=Path('../state/state.lsrk').read_text()
    i=state.index('fn ce_publication_new(')
    (root/'publication.lsrk').write_text('from "types.lsrk" import CePublicationState\n\npub '+state[i:state.index('\n\n',i)]+'\n')
    (root/'facts.lsrk').write_text(program('facts'))
    constants=Path('../state/support/prerequisites.lsrk').read_text()
    entries=[]
    for name in ('conditional_map','paths','turns'):
        file=name+'.lsrk'
        entries.append(file)
        text=Path(file).read_text().replace('../shared/','')
        text+='\n'+Path('oracle',name+'_tests.lsrk').read_text()
        if name=='paths':
            text+='\n'+'\n'.join(l for l in constants.splitlines() if l.startswith('const EA_'))+'\n'
        (root/file).write_text(text)
    suite=json.loads(run(laser,'test',*entries,'--json',cwd=root))
    assert suite['ok'] and not suite['entry_errors'] and suite['test_report_version']==2
    assert [row['path'] for row in suite['entries']]==entries
    for row in suite['entries']:
        assert row['status']=='complete' and row['tests'] and all(t['status']=='passed' for t in row['tests'])
    report['shared_imports']={r['path']:len(r['tests']) for r in suite['entries']}

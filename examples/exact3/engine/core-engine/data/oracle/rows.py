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

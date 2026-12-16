from pathlib import Path

def example(tree, rust):
    src=rust/'web/src'
    p=(src/'provenance.rs').read_text()
    b=(src/'build_record.rs').read_text()
    def leaf(s,start):
        i=s.index(start)
        return s[i:s.index('\n}',i)+2]+'\n'
    s=Path('oracle/differential.rs').read_text()
    s+=Path('oracle/adapter/table.rs').read_text().replace('crate::diagnostic::bytes','via_k::bytes')
    s+=Path('oracle/fixtures.rs').read_text()
    s+=leaf(p,'#[derive(Clone, Debug')
    s+=leaf(p,'pub(crate) fn key')
    s+='fn rust_why(bytes:&[u8], element:&str)->Result<Range,String>{\n'+leaf(p,'    let table: Provenance')
    s+=b[b.index('#[derive(PartialEq'):b.index('type Directory')]
    import json
    helper=Path('../shared/adapter/file_map.rs').resolve()
    s+=f'#[allow(dead_code)] #[path={json.dumps(str(helper))}] mod records_files;\n'
    s+='''use sha2::{Digest,Sha256};
struct Asset { digest:String }
fn rust_inputs(inputs:BTreeMap<String,Vec<u8>>,assets:&BTreeMap<String,Asset>)->Vec<u8>{
''' + b[b.index('        let mut inputs: BTreeMap'):b.index('        let mut changed =')] + 'serde_json::to_vec(&inputs).unwrap()\n}\n'
    s+='type Directory=(u64,u64,i64,i64);\n'
    s+='''fn rust_record(bytes:&[u8])->Result<BuildRecord,String>{
    let out=PathBuf::from("dest");
    let actual=(0,1,-1,2);
    let toolchain="tool";
    let app:Option<&Path>=None;
''' + leaf(b,'    let receipt: Receipt').replace('Ok(receipt)','Ok(receipt.build)')
    for name,folder in [('original',src), ('via_k',tree/'web/src')]:
        s+='#[allow(dead_code)] mod '+name+' {\n'+(folder/'diagnostic.rs').read_text()+'\n}\n'
    bridge=Path("oracle/adapter/receipt.rs").read_text()
    s+='use via_k::Fields;\nuse exact_session_host::{BuildStep,BuildInput};\n'
    s+=bridge[bridge.index('struct Previous'):bridge.index('fn read(')]
    s+=bridge[bridge.index('fn field('):bridge.index('impl Receipt')]
    d=tree/'web/examples'
    d.mkdir(exist_ok=True)
    (d/'web_records_diff.rs').write_text(s)

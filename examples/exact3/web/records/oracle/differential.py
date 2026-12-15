from pathlib import Path

def example(tree, rust):
    src=rust/'web/src'
    p=(src/'provenance.rs').read_text()
    b=(src/'build_record.rs').read_text()
    def leaf(s,start):
        i=s.index(start)
        return s[i:s.index('\n}',i)+2]+'\n'
    s=Path('oracle/differential.rs').read_text()
    s+=leaf(p,'#[derive(Clone, Debug')
    s+=leaf(p,'pub(crate) fn key')
    s+='fn rust_why(bytes:&[u8], element:&str)->Result<Range,String>{\n'+leaf(p,'    let table: Provenance')
    s+=b[b.index('#[derive(PartialEq'):b.index('type Directory')]
    s+='type Directory=(u64,u64,i64,i64);\n'
    s+='''fn rust_record(bytes:&[u8])->Result<BuildRecord,String>{
    let out=PathBuf::from("dest");
    let actual=(0,1,-1,2);
    let toolchain="tool";
    let app:Option<&Path>=None;
''' + leaf(b,'    let receipt: Receipt').replace('Ok(receipt)','Ok(receipt.build)')
    for name,folder in [('original',src), ('via_k',tree/'web/src')]:
        s+='#[allow(dead_code)] mod '+name+' {\n'+(folder/'diagnostic.rs').read_text()+'\n}\n'
    d=tree/'web/examples'
    d.mkdir(exist_ok=True)
    (d/'web_records_diff.rs').write_text(s)

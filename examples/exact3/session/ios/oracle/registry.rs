use std::path::{Path,PathBuf};
use serde::{Serialize,Deserialize};
use std::collections::BTreeSet;

fn literal(s:&[u8])->String{
    s.iter().map(|b|format!("\\x{b:02x}")).collect()
}
fn main(){
    for (i,text) in [
        r#"{"id":"","idle":0,"name":"p"}"#,
        r#"{"x":{"id":"ignore"},"na\u006de":"\u03A3","idle":18446744073709551615,"id":"d","app":null,"alternate":"a","container":"/ab","disposable":true}"#,
        r#"{"name":"pool","id":"\\","app":"","container":null,"idle":123456789012,"disposable":false}"#,
        r#"{"id":"a","name":"bad","name":"other","idle":1}"#,
        r#"{"name":"z","id":null,"idle":1}"#,
        r#"{"name":"z","id":"x","idle":1.0}"#,
        r#"{"name":"z","id":"x","idle":-1}"#,
        r#"{"name":"z","id":"x","idle":1,"app":{}}"#,
        r#"{"name":"z","id":"x","idle":1,"disposable":null}"#,
        r#"{"name":"z","id":"x","idle":1,"alternate":null,"container":null}"#,
        r#"{"name":"z","idle":0}"#,r#"{"name":"z","id":"i"}"#,r#"{"idle":1,"id":"i"}"#,
        r#"{"id":"d","idle":1,"name":"q"}!"#,"", "null","{"
    ].iter().enumerate(){
        println!("pub fn test_ios_read_row_{i}() -> bool:\n\tfacets fuel\n\tvar fields: FixedArray[u32,18]=fixed_new()\n\tvar dst: FixedArray[u8,256]=fixed_new()");
        println!("\tlet n=ios_read_row(s: b\"{}\", edit fields: fields.as_mut_slice(), edit dst: dst.as_mut_slice())",literal(text.as_bytes()));
        match serde_json::from_str::<Row>(text){
            Ok(row)=>{
                let mut total=0;
                for (j,field) in [Some(row.name.as_str()),Some(row.id.as_str()),row.app.as_deref(),row.alternate.as_deref(),row.container.as_deref().and_then(Path::to_str)].iter().enumerate(){
                    let p=j*3;
                    println!("\tif fields[{p}]!={}: return false",u32::from(field.is_some()));
                    if let Some(value)=field{
                        println!("\tif fields[{}]!={} or not dst.as_slice().eq_at(fields[{}],b\"{}\"): return false",p+2,value.len(),p+1,literal(value.as_bytes()));
                        total+=value.len();
                    }
                }
                println!("\treturn n=={total} and fields[15]=={} and fields[16]=={} and fields[17]=={}",row.idle as u32,row.idle>>32,u32::from(row.disposable));
            }
            Err(_)=>println!("\treturn n==-1")
        }
    }
    let paths=["z","a-b","a/b","a","a/b","b/c","b-","b/c/d","z"];
    let mut rows=vec![];
    let mut bytes=vec![];
    let mut unique=BTreeSet::new();
    for name in paths {
        let start=bytes.len();
        for c in Path::new(name).components(){
            bytes.extend_from_slice(c.as_os_str().as_encoded_bytes());
            bytes.push(0);
        }
        rows.extend([start,bytes.len()-start,1]);
        unique.insert(PathBuf::from(name));
    }
    println!("pub fn test_ios_captured() -> bool:\n\tfacets fuel\n\tvar rows: FixedArray[u32,{}]=fixed_new()\n\tvar ids: FixedArray[u32,{}]=fixed_new()",rows.len(),paths.len());
    for (i,x) in rows.iter().enumerate(){println!("\trows[{i}]={x}")}
    println!("\tif ios_inputs(store: b\"{}\", rows: rows.as_slice(), edit order: ids.as_mut_slice())!={}: return false",literal(&bytes),unique.len());
    for (i,path) in unique.iter().enumerate(){
        println!("\tif ids[{i}]!={}: return false",paths.iter().position(|s|Path::new(s)==path).unwrap());
    }
    println!("\treturn true");
}

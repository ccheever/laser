"""Expose private stock readers to the test input harvester."""
from pathlib import Path
import re

local = Path("dtcg/oracle")


def prepare(c, stock):
    pass


def instrument(c, dst, example):
    path = dst / "import/dtcg.rs"
    code = path.read_text()
    for name in ("segment","ident","kind","target","legacy","is_token","token_like","alias","extended","tokens","stem","set_id","scheme","is_dark"):
        code,n = re.subn(r"^fn "+name+r"\b", "pub(crate) fn "+name, code, flags=re.M)
        assert n==1, name
    start=code.index("struct Def {")
    end=code.index("\n}",start)
    fields=re.sub(r"^    (\w+):",r"    pub(crate) \1:",code[start:end],flags=re.M)
    code=code[:start]+"pub(crate) "+fields+code[end:]
    code+="""
pub(crate) fn sample_deref(input:&[(&str,&str)])->Result<(String,Value),String>{
    let files:Vec<(String,Value)>=input.iter().map(|(k,s)|serde_json::from_str(s)
        .map(|v|(k.to_string(),v)).map_err(|e|format!("{k}: {e}"))).collect::<Result<_,_>>()?;
    let (name,value)=&files[0];
    let (doc,v)=deref(&files,Doc{name,value},value,0)?;
    Ok((doc.name.to_string(),v))
}
pub(crate) fn sample_relative(name:&str,path:&str)->Result<String,String>{
    Doc{name,value:&Value::Null}.relative(path)
}
pub(crate) fn sample_root(name:&str,r:&str,top:&str)->Option<String>{
    root_set(Doc{name,value:&Value::Null},r,top)
}
"""
    c.write(path, code.replace("enum Kind {", "pub(crate) enum Kind {"))
    wire = Path("themes/oracle/json.rs").read_text()
    wire = wire[wire.index("fn json_wire"):wire.index("fn json_answer")]
    return example.replace("// JSON tree encoder", wire)

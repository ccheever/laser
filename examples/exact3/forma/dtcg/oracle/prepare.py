"""Expose private stock readers to the test input harvester."""
from pathlib import Path
import re

local = Path("dtcg/oracle")


def prepare(c, stock):
    pass


def instrument(c, dst, example):
    kinds = dst/"import/dtcg/kinds.rs"
    c.write(kinds,kinds.read_text().replace("use crate::import::colour_literal;", (local/"trace_colour.rs").read_text()))
    c.write(dst/"dpwire.rs",Path("check/oracle/design.rs").read_text())
    example=example.replace("mod samples {","mod dpwire; mod samples {")
    plan=dst/"import/dtcg/plan.rs"
    original=plan.read_text()
    start=original.index("    for d in &read.defs {")
    stop=original.index("    // Every path's colour in every tuple")
    sample="pub(super) fn sample(read:Read,prefix:&str,design:&Design)->Result<Vec<u8>,Vec<Diagnostic>>{\n"
    endpoint=original.index("    let why = other::refused(")
    resume=original.index("    for (path, why) in made.iter()")
    done=original.index("    let ops = reconcile(")
    trace='pub(super) fn decisions(read:Read,prefix:&str,design:&Design,answers:&mut Option<Vec<Option<String>>>)->Result<Vec<u8>,Vec<Diagnostic>>{\n'
    trace+=original[start:endpoint]+(local/"plan-land.rs").read_text()+original[resume:done]+(local/"plan-report.rs").read_text()
    c.write(plan,original+"\n"+sample+original[start:stop]+(local/"plan-sample.rs").read_text()+trace)
    path = dst / "import/dtcg.rs"
    code = path.read_text().replace("mod kinds;", "pub(crate) mod kinds;")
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
    code+=(local/"columns.rs").read_text()+(local/"resolution-sample.rs").read_text()
    code+="""
pub(crate) fn sample_modes(files:&[(String,String)],prefix:&str,design:&Design,limit:u64)->(Vec<u8>,u64){
    use crate::samples::{field,u};
    let mut out=vec![];
    let data=match read(files){
        Ok(r)=>r,
        Err(msg)=>{u(&mut out,2);out.extend(msg.as_bytes());return(out,0)}
    };
    let (result,cost)=crate::budget::measured(limit,||plan::sample(data,prefix,design));
    match result{
        Ok(data)=>(data,cost),
        Err(d)=>{
            assert_eq!(d.len(),1);
            u(&mut out,1);u(&mut out,d[0].line);u(&mut out,d[0].col);
            field(&mut out,d[0].id);field(&mut out,&d[0].message);
            (out,cost)
        }
    }
}
"""
    code+=(local/"plan-cases.rs").read_text()+(local/"pen-columns.rs").read_text()
    pen=dst/"import/dtcg/pen.rs"
    code_pen=pen.read_text()
    a=code_pen.index("    let refuse =",code_pen.index("pub fn import_within("))
    b=code_pen.index("    let mut import = planned(",a)
    sample="pub(crate) fn sample(file:&str,text:&str,prefix:&str,limit:u64)->Result<Vec<u8>,Vec<Diagnostic>>{\n"
    c.write(pen,code_pen+"\n"+sample+code_pen[a:b]+(local/"pen-sample.rs").read_text())
    c.write(path, code.replace("enum Kind {", "pub(crate) enum Kind {"))
    wire = Path("themes/oracle/json.rs").read_text()
    wire = wire[wire.index("fn json_wire"):wire.index("fn json_answer")]
    return example.replace("// JSON tree encoder", wire.replace("fn json_wire(", "pub(crate) fn json_wire("))


def bypass(c,src,group):
    path=src/"import/dtcg.rs"
    original=path.read_text()
    code=original[:original.index("mod resolve;")]
    code+='pub(crate) use kinds::colour;\npub use plan::{import, import_with};\nuse plan::planned;\n'
    code+="struct Read(Vec<u8>);\nimpl Read{fn packet(self)->Vec<u8>{self.0}}\n"
    code+=(local/"adapter/read.rs").read_text()
    wire=Path("themes/oracle/json.rs").read_text()
    code+=wire[wire.index("fn json_wire"):wire.index("fn json_answer")]
    c.write(path,code)
    kinds=src/"import/dtcg/kinds.rs"
    original=kinds.read_text()
    imports="use serde_json::Value;\nuse crate::import::colour_literal;\n"
    c.write(kinds,imports+(local/"adapter/kinds.rs").read_text()+original[original.index("#[cfg(test)]"):])
    c.write(src/"import/dtcg/resolve.rs","")
    c.write(src/"import/dtcg/plan.rs",(local/"adapter/plan.rs").read_text())
    c.write(src/"import/dtcg/pen.rs",(local/"adapter/pen.rs").read_text())
    return ['import/dtcg.rs', 'import/dtcg/kinds.rs', 'import/dtcg/resolve.rs', 'import/dtcg/plan.rs', 'import/dtcg/pen.rs']


def stress(c, stock):
    import runpy
    import transfers
    for probe in ("cases", "guards"):
        runpy.run_path(str(local / (probe + ".py")))["compare"](c, stock)
    transfers.compare(c, stock)

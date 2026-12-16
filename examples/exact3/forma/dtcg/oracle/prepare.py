"""Expose private stock readers to the test input harvester."""
from pathlib import Path
import re

local = Path("dtcg/oracle")


def prepare(c, stock):
    pass


def instrument(c, dst, example):
    kinds = dst/"import/dtcg/kinds.rs"
    c.write(kinds,kinds.read_text().replace("use crate::import::colour_literal;", (local/"trace_colour.rs").read_text()))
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
    c.write(path, code.replace("enum Kind {", "pub(crate) enum Kind {"))
    wire = Path("themes/oracle/json.rs").read_text()
    wire = wire[wire.index("fn json_wire"):wire.index("fn json_answer")]
    return example.replace("// JSON tree encoder", wire.replace("fn json_wire(", "pub(crate) fn json_wire("))


def kind_labels():
    # The planner borrows static labels. Generate the projection from
    # the actual K variant table, including each refusal.
    import json
    source = Path("dtcg/names.lsrk").read_text()
    tags = re.search(r'FORMA_KINDS: Slice\[u8\]=b"([^"]*)"', Path("values/measure.lsrk").read_text())[1].split()
    labels = re.findall(r'pos: 0,s: b"([^"]+)"', source[source.index("fn forma_dt_description"):])
    assert len(tags) == 9 and len(labels) == 7
    cases = ["0=>Kind::Colour,"]
    cases.extend(f"{i}=>Kind::Other({json.dumps(s)})," for i,s in enumerate(tags) if i)
    cases.extend(f"{9+i}=>Kind::Reported({json.dumps(s)})," for i,s in enumerate(labels))
    return "\n".join(cases)


def bypass(c,src,group):
    path = src/"import/dtcg.rs"
    original = path.read_text()
    code = original[:original.index("/// A name segment as an identifier")]
    code += original[original.index("/// What Forma makes of a `$type`"):original.index("fn kind(")]
    adapter = (group/"oracle/adapter/read.rs").read_text()
    code += adapter.replace("// Kind labels",kind_labels())
    wire = Path("themes/oracle/json.rs").read_text()
    code += wire[wire.index("fn json_wire"):wire.index("fn json_answer")]
    c.write(path, code)
    kinds = src/"import/dtcg/kinds.rs"
    original = kinds.read_text()
    value_adapter = (group/"oracle/adapter/kinds.rs").read_text()
    imports = "use serde_json::Value;\nuse crate::import::colour_literal;\n"
    c.write(kinds, imports + value_adapter + original[original.index("#[cfg(test)]"):])
    c.write(src/"import/dtcg/resolve.rs",(group/"oracle/adapter/resolve.rs").read_text())
    plan=src/"import/dtcg/plan.rs"
    code=plan.read_text()
    a=code.index("    let mut resolvers: Vec<Resolve>")
    b=code.index("    for &path in &paths",a)
    code=code[:a]+"""    let packet=super::resolve::Packet::new(defs,&names);
    let mut resolvers: Vec<Resolve> = winners.iter()
        .map(|w| Resolve::borrow(packet.clone(),w)).collect();
"""+code[b:]
    c.write(plan,code)
    return ["import/dtcg.rs (read, segment, ident, kind, is_dark, alias)", "import/dtcg/kinds.rs", "import/dtcg/resolve.rs"]

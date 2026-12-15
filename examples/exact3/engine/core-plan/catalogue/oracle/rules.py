"""Publish the literal macro arguments as K inputs, without running build.rs.

This development and drift-check tool resolves enum spellings and constants
only. No SUPPORT, property disposition, paint, reader or mask is computed here.
"""
import json
import re
from pathlib import Path


def literal(data):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else f'\\x{b:02x}' for b in data)+'"'


def declarations(tree):
    syntax=(tree/"engine/core-plan/tables/admission.in").read_text()
    inputs=re.sub(r'//.*','',syntax)
    def block(name):
        return inputs.split("    "+name+" {",1)[1].split("}",1)[0].strip()
    kernel=json.loads((tree/"kernel/tables/schema.json").read_text())
    def family(name,number,word):
        def normal(key):
            return key.replace("_","").lower()
        ids={normal(row[word]):row[number] for row in kernel[name]}
        return lambda key:ids[normal(key)]
    prop=family("props","id","name")
    style=family("styles","bit","field")
    node=family("nodeTypes","id","name")
    core=tree/"engine/core/src"
    def variants(file,name):
        body=(core/file).read_text().split("pub enum "+name+" {",1)[1].split("}",1)[0]
        return re.findall(r"^    (\w+),",body,re.M)
    layouts=variants("layout_seam/kind.rs","LayoutKind")
    strings=variants("scene_delta_properties.rs","StringProperty")
    styles=(core/"style_ir.rs").read_text()
    def lower(value):
        if value.startswith("Style(P::"):
            sym=value[9:-1]
            name=sym.split("[")[0]
            line=styles.split("pub const "+name+":",1)[1].split("=",1)[1].split(";",1)[0]
            index=int(sym[-2]) if "[" in sym else 0
            return 7 | (int(re.findall(r"Self\((\d+)\)",line)[index])<<8)
        if value.startswith("Node(LayoutKind::"):
            return 6 | (layouts.index(value.split("::")[1][:-1])<<8)
        if value.startswith("Property(StrField(S::"):
            return 2 | (6<<8) | (strings.index(value.split("::")[1][:-2])<<16)
        return dict(Metadata=0,ControlType=3,PlaceholderColour=4,**{
            "Property(Field::Text)":514,"Property(Role)":770,"Property(Heading)":1026})[value]

    out=["// Literal admission! arguments. Regenerate with oracle/rules.py.",
         "// Pairs are little-endian enum id and RHS. String lists use NUL separators."]
    def emit(name,raw):
        out.append(f"const CP_RULE_{name.upper()}: Slice[u8]={literal(raw)}")
    def packed(values):
        return b"".join(v.to_bytes(4,"little") for v in values)
    def pairs(name,items):
        emit(name,packed(v for pair in items for v in pair))
    def words(name,items):
        emit(name,b"".join(k.encode()+b"\0" for k in items))
    def names(group):
        return re.findall(r"(\w+),",block(group))
    kinds={"str":0,"bool":1,"int":2,"float":3}
    props=kernel["props"]
    by_id={r["id"]:kinds[r["kind"]] for r in props}
    emit("kind",bytes(by_id.get(i,255) for i in range(max(by_id)+1)))
    pairs("lowered",[(prop(k),lower(v)) for k,v in re.findall(r"(\w+) => (.*),",block("lowered"))])
    for name in ["refused","native_tables"]:
        emit(name,packed(map(prop,names(name))))
    for name in ["native_readers","scene_readers"]:
        items=re.findall(r"\((\d+), \[(.*?)\]\)",block(name))
        pairs(name,[(prop(k),int(bit)) for bit,keys in items for k in keys.split(", ")])
    pairs("scene_nodes",[(node(k),lower("Node(LayoutKind::"+v+")")) for k,v in re.findall(r"(\w+) => (\w+),",block("scene_nodes"))])
    for name in ["constructs","lists"]:
        items=re.findall(r'\("([^"]+)", (.*)\),',block(name))
        words(name,[k for k,_ in items])
        emit(name+"_rhs",packed(lower(v) for _,v in items))
    for name in ["unread","plain_text_none"]:
        emit(name,packed(map(style,names(name))))
    guards=re.findall(r"\((\w+), (\w+)\)",block("guards"))
    words("guards",[v for _,v in guards])
    emit("guards_rhs",packed(style(k) for k,_ in guards))
    for name in ["mutation_work","native","field_events"]:
        words(name,re.findall(r'"([^"]+)",',block(name)))
    hidden=re.search(r'HIDDEN_TEXT_STYLE: StyleId = StyleId::(\w+);',inputs)[1]
    command=re.search(r'ROOT_FONT_COMMAND: &str = "([^"]+)"',inputs)[1]
    out.append('const CP_RULE_HIDDEN: u32='+str(style(hidden)))
    emit('font',command.encode())
    return "\n".join(out)+"\n"


if __name__=="__main__":
    import os
    print(declarations(Path(os.environ["RUST_TREE"])),end="")

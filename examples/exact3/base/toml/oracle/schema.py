"""Extract only declarations for the Rust oracle, and static field metadata for K."""
from pathlib import Path
import re, struct, os

roots = ["ModuleSchema","ProtocolSchema","Ledger","Lock","Unit","Declarations","Owners","Revision","Exemptions","Defects","Growth","Ownership","Exceptions"]
sources = [
    ("loop/src/defects.rs",["Table","Defect"]),
    ("loop/src/tool_paths_tests.rs",["Exception"]),
    ("modules/schema/src/lib.rs",None),
    ("modules/schema/src/predicates.rs",["PredicateOp","PredicateTerm","ResponsePredicate","ProtocolSchema"]),
    ("contract/cli/tests/it/ahead.rs",["Ledger","App"]),
    ("loop/src/lock.rs",["Lock","Entry"]),
    ("loop/src/units.rs",["Unit","Awaited","Platform","Settings","Declarations"]),
    ("loop/src/owners.rs",["Owners","Shared","Owner"]),
    ("loop/src/checks.rs",["Table","Generator","Vendor"]),
    ("loop/src/checks/exemptions.rs",["Table","Row"]),
]
def split_fields(body):
    depth=0
    start=0
    for i,c in enumerate(body):
        if c in "({[<":depth+=1
        if c in ")}]>":depth-=1
        if c=="," and depth==0:
            yield body[start:i]
            start=i+1
    if body[start:].strip():yield body[start:]

def generate(rust,work):
    decls=["use serde::{Deserialize,Serialize}; use std::collections::BTreeMap;",
           "type Counts = BTreeMap<String, usize>;"]
    types={}
    for path,names in sources:
        code=(rust/path).read_text()
        if names is None:
            code=code[:code.index('pub struct SchemaError')]
            decls.extend(re.findall(r'const fn default_\w+\(\).*?\n}',code,re.S))
        for m in re.finditer(r'^#\[derive\(([^)]*)\)\]\n((?:#\[serde[^\n]*\n)*)(?:pub(?:\(\w+\))? )?(struct|enum) (\w+) \{(.*?)\n\}',code,re.S|re.M):
            derive,attrs,kind,name,body=m.groups()
            if 'Deserialize' not in derive or (names and name not in names):continue
            if name=="Table": name="Defects" if "defects" in path else "Exemptions" if "exemptions" in path else "Revision"
            # The skipped workspace object has no TOML representation.
            body=body.replace('crate::hourly::artifacts::Workspaces','()')
            rust_body=body.replace('_reason: Option<serde::de::IgnoredAny>', '#[serde(skip_serializing)] _reason: Option<serde::de::IgnoredAny>')
            derive=derive.replace("serde::Deserialize","Deserialize")
            if "Serialize" not in derive: derive+=", Serialize"
            decls.append(f'#[derive({derive})]\n{attrs}{kind} {name} {{{rust_body}\n}}')
            assert name not in types
            types[name]=(kind,attrs,re.sub(r'//[^\n]*','',body))
    decls.append('fn reference(schema:u32,doc:&str)->Result<toml::Value,toml::de::Error>{match schema {')
    decls.append("""10=>{
        let mut table:toml::Table=toml::from_str(doc)?;
        if let Some(v)=table.remove("grow"){
            let a:Vec<(i64,String)>=v.try_into()?;
            let mut output=toml::Table::new();
            output.insert("grow".into(),toml::Value::try_from(a).unwrap());
            Ok(toml::Value::Table(output))
        }else{Ok(toml::Value::Table(toml::Table::new()))}
    },
    11=>{
        let mut table:toml::Table=toml::from_str(doc)?;
        table.retain(|k,_|matches!(k,"check"|"prepare"|"budget_ms"|"measured_ms"|"readings_ms"|"package"|"paths"));
        toml::Value::Table(table).try_into::<Unit>().map(|v|toml::Value::try_from(v).unwrap())
    },""")
    for i,name in enumerate(roots):
        if i in (10,11):continue
        if i==12:name="BTreeMap<String,Exception>"
        decls.append(f'{i}=>toml::from_str::<{name}>(doc).map(|v|toml::Value::try_from(v).unwrap()),')
    decls.append('_=>unreachable!()}}')
    (work/"types.rs").write_text('\n'.join(decls))
    # Codes 1..3 are open, closed and tagged structs, 4..6 enum, vec and map.
    scalars=['String','bool','u32','i32','u64','usize','i64','f64','serde::de::IgnoredAny']
    definitions={name:(i+7,[]) for i,name in enumerate(scalars)}
    def field_type(t):
        t=t.strip().replace("Counts","BTreeMap<String, usize>")
        if t.startswith(("Option<","Box<")):return field_type(t[t.index("<")+1:-1])
        if t.startswith("Vec<"):definitions[t]=(5,[("",field_type(t[4:-1]),0)])
        if t.startswith("BTreeMap<"):definitions[t]=(6,[("",field_type(t.split(",",1)[1][:-1]),0)])
        if t=="[u64; 5]":definitions[t]=(16,[("","u64",0)])
        return t
    def fields(body,defaults=False):
        result=[]
        for f in split_fields(body):
            if not f.strip() or "#[serde(skip)]" in f:continue
            attr=" ".join(re.findall(r'#\[serde\((.*?)\)\]',f))
            plain=re.sub(r'#\[.*?\]|pub(?:\(\w+\))? ','',f).strip()
            name,t=map(str.strip,plain.split(':',1))
            rename=re.search('rename = "(.*?)"',attr)
            if rename:name=rename[1]
            if 'flatten' in attr:
                result.extend(fields(types[t][2]))
                continue
            mode=1 if defaults or "default" in attr else 0
            if t.startswith('Option<'): mode=2
            for i,key in enumerate(["default_latest_window_ms","default_contention","default_receipt_class"]):
                if key in attr:mode=i+3
            result.append((name,field_type(t),mode))
        return result
    for name,(kind,attrs,body) in types.items():
        if kind=="struct":
            definitions[name]=(2 if "deny_unknown_fields" in attrs else 1,fields(body,'default' in attrs))
        else:
            variants=[]
            tagged="tag =" in attrs
            for part in split_fields(body):
                part=part.replace("#[default]","").strip()
                if not part:continue
                variant=part.split('{')[0].strip()
                label=re.sub(r'(?<!^)([A-Z])',r'-\1',variant).lower()
                target="String"
                if tagged:
                    target=name+"."+variant
                    sub=fields(part.split('{',1)[1].rsplit('}',1)[0]) if '{' in part else []
                    definitions[target]=(1,[("kind","String",0)]+sub)
                variants.append((label,target,0))
            definitions[name]=(3 if tagged else 4,variants)
    definitions["Exceptions"]=(6,[("","Exception",0)])
    definitions["Growth"]=(1,[("grow","GrowthList",2)])
    definitions["GrowthList"]=(5,[("","GrowthPair",0)])
    definitions["GrowthPair"]=(17,[("","i64",0),("","String",0)])
    definitions["Ownership"]=(1,definitions["Unit"][1])
    # Absolute u32 pointers. Type = opcode, field count, name length, name.
    # Each field = type pointer, default mode, name length, name.
    def encode(offsets):
        data=bytearray(len(roots)*4)
        for name,(tag,entries) in definitions.items():
            offsets[name]=len(data)
            data.extend(bytes([tag,len(entries),len(name)])+name.encode())
            for key,t,mode in entries:
                assert t in definitions,(name,key,t)
                data.extend(struct.pack('<IBB',offsets.get(t,0),mode,len(key))+key.encode())
        for i,name in enumerate(roots):struct.pack_into('<I',data,4*i,offsets[name])
        return data
    offsets={}
    encode(offsets)
    data=encode(offsets)
    (work/"schema.bin").write_bytes(data)
    return ''.join(f'\\x{b:02x}' for b in data)

if __name__=="__main__":
    print(generate(Path(os.environ["RUST_TREE"]),Path(os.environ["LIBDIR"])))

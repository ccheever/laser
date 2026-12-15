from pathlib import Path

def replace(path, start, end, fragment):
    text=path.read_text()
    a=text.index(start)
    b=text.index(end,a+len(start))
    path.write_text(text[:a]+fragment+"\n"+text[b:])

def snippet(name):
    return Path("oracle/adapter",name+".rs").read_text()

def apply(src):
    replace(src/"template.rs","pub fn address(","/// One direct binding",snippet("template"))
    replace(src/"template/delivered.rs","/// The resource","impl Forest {",snippet("delivered"))
    replace(src/"template/components.rs","/// Classify","/// Lowered once",snippet("projection")+snippet("components"))
    mounted=src/"mounted.rs"
    replace(mounted,"    pub fn mount(","/// Decode only",snippet("mounted"))
    mounted.write_text(mounted.read_text().replace("use alloc::collections::BTreeMap;","").replace("BTreeMap<SlotId, (NodesId, Option<StrId>)>","Vec<u64>"))

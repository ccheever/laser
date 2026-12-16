"""Install the K tables in a scratch copy of the Rust callback."""
from pathlib import Path

def tables(text):
    def sub(a,b):
        nonlocal text
        assert a in text,a
        text=text.replace(a,b)
    sub("    slots::Slots,","")
    sub("groups: Slots<(u32, u32)>","groups: Table<14>")
    sub("compute_groups: Table<14>","compute_groups: Table<34>")
    sub("Slots<Bound>","Table<15>")
    sub("Slots::default()","Table::default()")
    for field,t,tag in [("modules","ShaderKey",4),("buffer_sizes","u64",0),("samplers","(bool, bool)",3)]:
        sub(f"{field}: BTreeMap<u32, {t}>",f"{field}: Table<{tag}>")
        sub(f"{field}: BTreeMap::new()",f"{field}: Table::default()")
    sub("std::collections::BTreeSet<u32>","Table<25>")
    sub("std::collections::BTreeSet::new()","Table::default()")
    sub("self.presented_surfaces.insert(surface.0)","self.presented_surfaces.put(surface.0,[0;5])")
    sub("self.modules.get(&index)","self.modules.read(index)")
    sub("self.shaders.get(key).map(Rc::as_ref)","self.shaders.values().nth(key[0] as usize).map(Rc::as_ref)")
    sub("let shader = self.shaders.get(key).ok_or(", "let (id,shader) = registry(self.shaders,key).ok_or(")
    sub("self.modules.insert(h.index, *key);","self.modules.put(h.index,[id,0,0,0,0]);")
    sub("self.buffer_sizes.insert(h.index, size);","self.buffer_sizes.put(h.index,[size,0,0,0,0]);")
    sub("self.buffer_sizes.get(&index).copied()","self.buffer_sizes.read(index).map(|a|a[0])")
    sub("self.samplers.insert(h.index, (d.compare.is_some(), linear));","self.samplers.put(h.index,[d.compare.is_some() as u64,linear as u64,0,0,0]);")
    sub("self.samplers.get(&index).copied()","self.samplers.read(index).map(|a|(a[0]!=0,a[1]!=0))")
    sub(".set(*slot, (h.index, h.generation))",".put(*slot,[h.index as u64,h.generation as u64,0,0,0])")
    start=text.index("                let fits =")
    end=text.index("                if !matches",start)
    text=text[:start]+"                let matches=destination(self.surfaces,self.offscreen,surface.0,d.size,d.format);\n"+text[end:]
    start=text.index("                let same =")
    end=text.index("                    self.rebound(Rebound::Vertices)",start)
    text=text[:start]+"""                let whole=*offset==0 && self.buffer_size(h.index)==Some(*size);
                let bound=Bound{buffer:h.index,size:*size,offset:*offset,whole};
                if self.pass.vertices.set(*slot,bound) {
"""+text[end:]
    return text+"\n"+Path("oracle/adapter/maps.in").read_text()

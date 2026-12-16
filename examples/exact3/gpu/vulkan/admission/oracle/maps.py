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

def views(text):
    def replace(start,end,body):
        nonlocal text
        a=text.index(start)
        b=text.index(end,a)
        text=text[:a]+body+text[b:]
    for name,tag in [("minimums",8),("compute_minimums",31)]:
        text=text.replace(f"    {name}: BTreeMap<u32, Minimums>",f"    {name}: MinimumTable<{tag}>")
        text=text.replace(f"    {name}: BTreeMap::new()",f"    {name}: MinimumTable::default()")
    replace("                    let kind = layout","                    match entry.resource",
            "                    let kind=declaration(layout,entry.binding,4096)?;\n")
    replace("                let size = view.attachment_size","                self.pass = Pass {",
            "                let size=pass_size(desc.colors.len(),desc.depth.is_some(),view.attachment_size(&first),limits)?;\n")
    replace("                let (x, y, w, h)","                    return Err(\"Vulkan viewport",
            "                if !viewport(v,limits){\n")
    replace("        for (&(group, slot), &minimum)","        self.sampling(pipeline, view)?;",
            '''        if !required(self.pipeline_minimums(index),|g|view.group(g),4096)? {
            return Err("Vulkan shader buffer binding too small; fix: bind the reflected minimum bytes".into());
        }
''')
    replace("        let groups = view.layout(&pipeline.layout)?", "\n    }\n}\n\n#[cfg(test)]",
            '''        let mut q=[0;40];
        for (slot,_) in view.layout(&pipeline.layout)?.iter().enumerate(){
            sample_page(&mut q,view.group(slot as u32)?,|b|Ok(match b.resource {
                BindingResource::Sampler(s)=>(0,self.sampler(s.index).1 as u64),
                BindingResource::Texture(v)=>{
                    let f=view.attachment(&v)?.format;
                    (f as u64,self.formats.optimal(cv::format(f)).as_raw() as u64)
                }
                BindingResource::Buffer(..)=>(0,0)
            }))?;
        }
        sampled(q)''')
    return text

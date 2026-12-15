// Flat boundary format. Strings are pairs of byte offset and length.
// These views are borrowed from the existing plan for one synchronous call.
#[derive(Default)]
pub(crate) struct Input {
    pub m: Vec<u32>,
    pub data: Vec<u8>,
}
impl Input {
    pub fn new(m: &[u32]) -> Self {
        Self { m:m.to_vec(), data:Vec::new() }
    }
    pub fn text(&mut self,s:&str) {
        self.m.extend([u32::try_from(self.data.len()).unwrap(),u32::try_from(s.len()).unwrap()]);
        self.data.extend(s.as_bytes());
    }
    pub fn code(&mut self,plan:&crate::plan::Plan,ops:&[exact_plan::bytecode::Instruction]) {
        for i in ops {
            let fields = if i.op==exact_plan::Opcode::Record {
                plan.type_(exact_plan::TypesId(i.args[0] as u32)).fields.len
            } else {0};
            self.m.extend([i.pc as u32,i.op as u32,i.args[0] as u32,i.args[1] as u32,i.args[2] as u32,fields]);
        }
    }
}
impl Input {
    pub fn keep(plan:&crate::plan::Plan,census:&crate::census::Census)->Self {
        let flags=census.embed.is_some() as u32 | ((census.fragment.is_some() as u32)<<1)
            | ((crate::admission::auth::declared(plan) as u32)<<2) | ((plan.facts.cold_region.is_some() as u32)<<3);
        let mut input=Self::new(&[flags,plan.resources.len() as u32]);
        for r in &plan.resources {
            let row=r.keep as u32 | ((r.transient as u32)<<1) | ((r.placeholder.is_some() as u32)<<2)
                | ((!r.each.is_empty() as u32)<<3) | ((crate::resource::sources::platform(plan,r) as u32)<<4)
                | ((crate::world::resource(plan,r) as u32)<<5) | ((crate::app_data::esm::resource(plan,r) as u32)<<6);
            input.m.push(row);
            input.text(plan.str(r.source));
        }
        for f in &plan.fetches {
            input.text(plan.str(plan.sources[f.source.0 as usize].name));
            let parts:Vec<_>=plan.fetch_parts(f.headers).collect();
            input.m.push(parts.len() as u32);
            for (k,v) in parts {input.text(k); input.text(v);}
        }
        input
    }
}

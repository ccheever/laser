impl Settings {
    pub(crate) fn history_rows(&self, input:&mut crate::history_input::Input) {
        for (name,slot) in &self.slots {
            input.text(name);
            input.m.push(slot.from.len() as u32);
            for legacy in &slot.from {
                input.text(&legacy.key);
                input.m.push(legacy.path.len() as u32);
                for component in &legacy.path {input.text(component);}
            }
        }
    }
    pub(crate) fn history_header(&self)->(&str,u32) {(&self.namespace,self.version.get())}
}

// Input is already a serde_json::Value. Pass its tagged tree with subtree
// end offsets, retaining member order and scalar spellings without knowing
// which fields the target type accepts.
pub(crate) fn history_shape(raw:&Value,app:&str)->crate::history_input::Input {
    use crate::history_input::Input;
    enum Work<'a>{Node(&'a Value),Key(&'a str),Close(usize)}
    let mut a=Input::default();
    a.text(app);
    let mut pending=vec![Work::Node(raw)];
    while let Some(job)=pending.pop(){
        let pos=a.m.len();
        match job{
            Work::Close(i)=>a.m[i+3]=pos as u32,
            Work::Key(k)=>{a.m.push(5);a.text(k);a.m.extend([(pos+5) as u32,0]);}
            Work::Node(v)=>{
                pending.push(Work::Close(pos));
                let mut size=0;
                match v{
                    Value::Null=>{a.m.push(0);a.text("");},
                    Value::Bool(b)=>{a.m.push(1);a.text(if *b{"true"}else{"false"});},
                    Value::Number(n)=>{
                        a.m.push(if n.is_u64(){2}else if n.is_i64(){3}else{4});
                        a.text(&n.to_string());
                    },
                    Value::String(s)=>{a.m.push(5);a.text(s);},
                    Value::Array(items)=>{
                        a.m.push(6);a.text("");size=items.len();
                        pending.extend(items.iter().rev().map(Work::Node));
                    }
                    Value::Object(map)=>{
                        a.m.push(7);a.text("");size=map.len();
                        for (k,v) in map.iter().rev(){pending.push(Work::Node(v));pending.push(Work::Key(k));}
                    }
                }
                a.m.extend([0,size as u32]);
            }
        }
    }
    a
}

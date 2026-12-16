        let mut plan=Vec::new();
        for n in [self.plan.strings.len(),self.plan.slots.len(),self.plan.derives.len(),
                  self.plan.types.len(),self.plan.resources.len(),self.plan.mutations.len()] {
            plan.extend(u32::try_from(n).unwrap().to_le_bytes());
        }
        let evaluate=|i:usize| {
            let mut size=256;
            'retry: loop {
                let mut state=[0u64;17];
                state[1]=n;
                let mut heap=vec![0;size];
                let mut mem=vec![0;size];
                let mut reply=Vec::new();
                loop {
                    // Admitted expressions cannot call a function or inspect schema data.
                    let tag=k::eval::ce_drive(&steps,&plan,&reply,&mut state,&mut mem,&mut heap,
                        &mut [],&mut [],&mut [],&mut []).unwrap();
                    if tag==u32::MAX-7 || tag==u32::MAX-2 {
                        size=crate::vp::grow(size)?;
                        continue 'retry;
                    }
                    let id=state[12] as usize;
                    if tag==0 {
                        let v=&heap[id..state[13] as usize];
                        return k::web_viewport_scalar(v).unwrap().then(||v.to_vec())
                    }
                    reply.clear();
                    match tag {
                        102=>encode(&Value::str(self.plan.str(exact_plan::StrId(id as u32))),&mut reply),
                        107=>reply.extend_from_slice(self.derives.get(id,i)?),
                        108=>{
                            let field=(*self.fields.get(id)?)?;
                            let row=&self.plan.resources[id];
                            let arity=self.plan.type_(row.ty).fields.len;
                            reply.resize(usize::try_from(arity).ok()?.checked_add(15)?,0);
                            let len=k::web_viewport_resource(arity,field.try_into().ok()?,i as u32,&mut reply).unwrap();
                            reply.truncate(usize::try_from(len).ok()?);
                        },
                        _=>return None,
                    }
                }
            }
        };
        Some([evaluate(0)?,evaluate(1)?,evaluate(2)?])
    }
    fn read(&self,code:Code)->Option<Choices>{
        let [a,b,c]=self.read_encoded(code)?;
        Some([decode(&a)?,decode(&b)?,decode(&c)?])
    }
}

fn decode(v:&[u8])->Option<Value>{
    match v[0] {
        0=>Some(Value::Number(f64::from_le_bytes(v[1..].try_into().ok()?))),
        1=>Some(Value::Bool(v[1]!=0)),
        2=>Some(Value::str(std::str::from_utf8(&v[5..]).ok()?)),
        _=>None,
    }
}

fn encode(v:&Value,buf:&mut Vec<u8>){
    match v {
        Value::Number(n)=>{buf.push(0);buf.extend(n.to_le_bytes())},
        Value::Bool(b)=>buf.extend([1,*b as u8]),
        v=>{
            let s=v.as_str().unwrap();
            buf.push(2);
            buf.extend((s.len() as u32).to_le_bytes());
            buf.extend(s.as_bytes());
        }
    }
}

fn literal(plan:&mut exact_plan::Plan,value:&Value)->Code {
    let (tag,bits)=match value {
        Value::Number(n)=>(0,n.to_bits()),
        Value::Bool(b)=>(1,u64::from(*b)),
        v=>{
            let name=v.as_str().unwrap();
            let mut text=String::new();
            let ends=plan.strings.iter().map(|s|{text.push_str(s);text.len() as u32}).collect::<Vec<_>>();
            let id=usize::try_from(k::web_viewport_intern(name.as_bytes(),text.as_bytes(),&ends).unwrap()).unwrap();
            if id==ends.len(){plan.strings.push(name);}
            (2,id as u64)
        }
    };
    let mut body=[0;10];
    let len=u32::try_from(k::web_viewport_literal(tag,bits,&mut body).unwrap()).unwrap();
    let code=plan.code.to_mut();
    let offset=u32::try_from(code.len()).unwrap();
    code.extend(&body[..len as usize]);
    Code{offset,len}
}

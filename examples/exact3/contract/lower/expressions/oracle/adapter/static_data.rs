use crate::{err, LowerError, Lowerer};
use contract_syntax::Span;
use contract_types::Ty;
use exact_plan::asm::Asm;
use exact_plan::{DerivesId, Opcode};

impl Lowerer<'_> {
    pub(crate) fn emit_static_data_ref(&mut self, asm: &mut Asm, name: &str, span: Span) -> Result<Ty, LowerError> {
        let bindings=&self.types.shapes.static_data;
        let mut text=vec![];
        let mut ends=Vec::with_capacity(bindings.len());
        for key in bindings.keys() {
            text.extend(key.as_bytes());
            ends.push(u32::try_from(text.len()).unwrap());
        }
        let init=self.static_data_derives.is_empty();
        if init { self.static_data_derives.resize(bindings.len(),0); }
        let binding=cl_ffi::cl_expr_static_binding(&text,&ends,name.as_bytes(),&mut self.static_data_derives,init).unwrap();
        let Some((ty,bytes))=bindings.values().nth(binding as usize).cloned() else {
            return err("lower-unknown-name", format!("unknown name `{name}`"), span);
        };
        let mode=cl_ffi::cl_expr_static_ref(&mut self.static_data_derives,binding,self.in_early_root_slot_init,u32::MAX).unwrap();
        match mode>>32 {
            0 => { self.constant_k(asm,&bytes,&ty,name,span,false)?; },
            1 => {
                let mut body=Asm::new();
                let id=self.constant_k(&mut body,&bytes,&ty,name,span,true)?.unwrap();
                let mut buf=vec![0;name.len()+6];
                let n=cl_ffi::cl_expressions_derive_name(name.as_bytes(),&mut buf).unwrap();
                let code=self.b.code(body);
                let d=self.b.derive(std::str::from_utf8(&buf[..n as usize]).unwrap(),id,code);
                let published=cl_ffi::cl_expr_static_ref(&mut self.static_data_derives,binding,false,d.0).unwrap();
                assert_eq!(published>>32,2);
                asm.load_derive(DerivesId(published as u32));
            }
            2 => {asm.load_derive(DerivesId(mode as u32));}
            _ => panic!("invalid cache projection"),
        }
        Ok(ty)
    }

    fn constant_k(&mut self, asm:&mut Asm, bytes:&[u8], ty:&Ty, name:&str, span:Span, derive:bool)->Result<Option<exact_plan::TypesId>,LowerError> {
        let mut types=vec![ty.clone()];
        let mut rows=vec![];
        let mut i=0;
        let mut seen=std::collections::BTreeMap::new();
        while i<types.len() {
            let start=types.len();
            let kind=match types[i].clone() {
                Ty::Option(inner)=>{types.push(*inner);1}
                Ty::List(inner)|Ty::BoundedList(inner,_)=>{types.push(*inner);2}
                Ty::Record(shape)|Ty::TaggedEnum(shape)=>{
                    if let Some(triple)=seen.get(&shape).copied() {
                        let triple:[u32;3]=triple;
                        rows.extend(triple);
                        i+=1;
                        continue
                    }
                    let tagged=matches!(types[i],Ty::TaggedEnum(_));
                    let fields=if tagged {self.types.shapes.enum_record_fields(&shape)}
                        else {self.types.shapes.map.get(&shape).cloned()};
                    types.extend(fields.unwrap_or_default().into_iter().map(|(_,t)|t));
                    let kind=if tagged {4} else {3};
                    seen.insert(shape,[kind,start as u32,(types.len()-start) as u32]);
                    kind
                }
                _=>0,
            };
            rows.extend([kind,u32::try_from(start).unwrap(),u32::try_from(types.len()-start).unwrap()]);
            i+=1;
        }
        let mut ops=vec![0;64];
        let mut text=vec![0;bytes.len()];
        let size=loop {
            let result=cl_ffi::cl_expr_static_data(bytes,&rows,&mut ops,&mut text).unwrap();
            let index=result as u32 as usize;
            match result>>32 {
                0=>break index,
                1=>{
                    let mut msg=[0;128];
                    let n=cl_ffi::cl_expressions_data_error(index as u32,ops[0],ops[1],&mut msg).unwrap();
                    let reason=std::str::from_utf8(&msg[..n as usize]).unwrap();
                    return err("lower-data-value",format!("failed to decode validated static data `{name}`: {reason}"),span)
                }
                2=>ops.resize(ops.len()*2,0),
                3=>return err("lower-data-value",format!("cannot emit static data value of type `{}`",types[index]),span),
                4=>{
                    let (kind,n)=match &types[index] {
                        Ty::TaggedEnum(n)=>("tagged enum",n),
                        Ty::Record(n)=>("record",n),
                        _=>unreachable!()
                    };
                    return err("lower-data-shape",format!("static data {kind} field count mismatch for `{n}`"),span)
                }
                _=>panic!("invalid static projection"),
            }
        };
        let id=if derive {Some(self.ty_id(ty)?)} else {None};
        let mut records=Vec::new();
        for pair in ops[..size].chunks_exact(2) {
            let arg=pair[1];
            match pair[0] {
                0=>{asm.number(f64::from_bits(arg));}
                1=>{asm.bool(arg!=0);}
                2=>{
                    let start=arg as u32 as usize;
                    let len=(arg>>32) as usize;
                    asm.str(self.b.str(std::str::from_utf8(&text[start..start+len]).unwrap()));
                }
                3=>{asm.simple(Opcode::None);}
                4=>{asm.simple(Opcode::Unit);}
                5=>{asm.simple(Opcode::Some);}
                13=>{asm.record(records.pop().unwrap());}
                14=>{asm.list(arg as u32);}
                61=>records.push(self.ty_id(&types[arg as usize])?),
                _=>panic!("bad static operation")
            }
        }
        Ok(id)
    }
}

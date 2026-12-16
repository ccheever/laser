use crate::{err, LowerError, Lowerer};
use contract_syntax::Span;
use contract_types::Ty;
use exact_plan::asm::Asm;
use exact_plan::TypesId;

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
            return data_error(0,name,&[],span);
        };
        let mode=cl_ffi::cl_expr_static_ref(&mut self.static_data_derives,binding,self.in_early_root_slot_init,u32::MAX).unwrap();
        let (types,rows)=self.expressions_types(&ty);
        let mut ops=vec![0;64];
        let mut text=vec![0;bytes.len()];
        let size=loop {
            let result=cl_ffi::cl_expr_static_program(mode,&bytes,&rows,&mut ops,&mut text).unwrap();
            match result>>32 {
                0=>break result as usize,
                1=>{
                    let mut msg=[0;128];
                    let n=cl_ffi::cl_expressions_data_error(result as u32,ops[0],ops[1],&mut msg).unwrap();
                    return data_error(1,name,&msg[..n as usize],span)
                }
                2=>ops.resize(crate::expr::grow_projection(ops.len()),0),
                _=>panic!("invalid static projection"),
            }
        };
        let mut replies=vec![TypesId(0);size];
        let mut private=None;
        let mut code=None;
        let mut derived=u32::MAX;
        for pos in (0..size).step_by(2) {
            let op=u32::try_from(ops[pos]).expect("static opcode");
            let arg=ops[pos+1];
            let value=match op {
                61=>{replies[pos]=self.ty_id(&types[arg as usize])?;continue}
                62=>{replies[pos]=self.ty_id(&types[arg as usize])?;private=Some(Asm::new());continue}
                63=>{code=Some(crate::expr::finish(&mut self.b,private.take().unwrap()));continue}
                64=>{
                    let mut buf=vec![0;name.len()+6];
                    let n=cl_ffi::cl_expressions_derive_name(name.as_bytes(),&mut buf).unwrap();
                    let label=std::str::from_utf8(&buf[..n as usize]).unwrap();
                    derived=self.b.derive(label,replies[0],code.unwrap()).0;
                    continue
                }
                65=>{
                    let confirmed=cl_ffi::cl_expr_static_ref(&mut self.static_data_derives,binding,false,derived).unwrap();
                    assert_eq!(confirmed,0x200000000|u64::from(derived));
                    continue
                }
                66 if arg==u64::from(u32::MAX)=>u64::from(derived),
                67=>{
                    let actual=&types[arg as u32 as usize];
                    return match (arg>>32,actual) {
                        (4,Ty::TaggedEnum(n))=>data_error(5,n,&[],span),
                        (4,Ty::Record(n))=>data_error(4,n,&[],span),
                        _=>data_error(3,&actual.to_string(),&[],span),
                    }
                }
                2=>{
                    let start=arg as u32 as usize;
                    let len=(arg>>32) as usize;
                    u64::from(self.b.str(std::str::from_utf8(&text[start..start+len]).unwrap()).0)
                }
                13=>u64::from(replies[arg as usize].0),
                _=>arg,
            };
            let mut fragment=[0;9];
            let len=cl_ffi::cl_expr_static_emit(op,value,&mut fragment).unwrap();
            private.as_mut().unwrap_or(&mut *asm).expressions_append(&fragment[..len as usize]);
        }
        Ok(ty)
    }
}

fn data_error(kind:u32,name:&str,reason:&[u8],span:Span)->Result<Ty,LowerError>{
    let mut text=vec![0;name.len()+reason.len()+80];
    let n=cl_ffi::cl_expr_static_message(kind,name.as_bytes(),reason,&mut text).unwrap();
    let id=match kind {0=>"lower-unknown-name",4|5=>"lower-data-shape",6=>"lower-data-list-size",_=>"lower-data-value"};
    err(id,String::from_utf8(text[..n as usize].to_vec()).unwrap(),span)
}

impl Lowerer<'_>{
    pub(crate) fn expressions_types(&self,ty:&Ty)->(Vec<Ty>,Vec<u32>){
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
                    let tagged=matches!(types[i],Ty::TaggedEnum(_));
                    if let Some(triple)=seen.get(&(tagged,shape.clone())).copied() {
                        let triple:[u32;3]=triple;
                        rows.extend(triple);
                        i+=1;
                        continue
                    }
                    let fields=if tagged {self.types.shapes.enum_record_fields(&shape)}
                        else {self.types.shapes.map.get(&shape).cloned()};
                    types.extend(fields.unwrap_or_default().into_iter().map(|(_,t)|t));
                    let kind=if tagged {4} else {3};
                    seen.insert((tagged,shape),[kind,u32::try_from(start).expect("projection exceeds u32"),u32::try_from(types.len()-start).expect("type width")]);
                    kind
                }
                _=>0,
            };
            rows.extend([kind,u32::try_from(start).unwrap(),u32::try_from(types.len()-start).unwrap()]);
            i+=1;
        }
        (types,rows)
    }
}

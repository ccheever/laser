use crate::expr::{compile, LocalScope};
use crate::{err, LowerError, Lowerer};
use contract_syntax::{EnumMatchArm, Expr, IdCarrier, Span};
use contract_types::{Ref, Scope, Ty};
use exact_plan::asm::Asm;
use exact_plan::{Stdlib, TypesId};

fn carrier(ty:&Ty)->u32 {
    match ty {Ty::Id(_,IdCarrier::Number)=>1,Ty::Id(_,IdCarrier::String)=>2,_=>0}
}

pub(crate) fn coerce_id(asm:&mut Asm,have:&Ty,want:&Ty){
    let same=matches!((have,want),(Ty::Id(a,_),Ty::Id(b,_)) if a==b);
    if cl_ffi::cl_expr_coerce_id(carrier(have),carrier(want),same).unwrap(){
        asm.call(Stdlib::ToString);
    }
}

pub(crate) fn compile_format_id(l:&mut Lowerer<'_>,asm:&mut Asm,args:&[Expr],span:Span,scope:&Scope,locals:&mut u16)->Result<Ty,LowerError>{
    if cl_ffi::cl_expr_format_id(u32::try_from(args.len()).expect("projection exceeds u32"),0).unwrap()==u32::MAX {
        return err("lower-format-id","`formatId` takes one `Id<T>`",span)
    }
    let have=compile(l,asm,&args[0],scope,locals)?;
    if cl_ffi::cl_expr_format_id(1,carrier(&have)).unwrap()==1 {asm.call(Stdlib::ToString);}
    Ok(Ty::String)
}

pub(crate) fn enum_ty_id(l:&mut Lowerer<'_>,name:&str)->Result<TypesId,LowerError>{
    let mut cache=[l.ty_ids.get(name).map_or(u32::MAX,|id|id.0)];
    let fields=l.types.shapes.enum_record_fields(name).unwrap_or_default();
    let mut ids=vec![u32::MAX;fields.len()];
    let mut pos=0;
    let mut created=u32::MAX;
    loop {
        let request=cl_ffi::cl_expr_enum_ty_id(&mut cache,0,&ids[pos..],created).unwrap();
        match request>>32 {
            0=>{
                let id=TypesId(request as u32);
                if created!=u32::MAX {l.ty_ids.insert(name.into(),id);}
                return Ok(id)
            }
            1=>{
                let i=pos+request as u32 as usize;
                ids[i]=l.ty_id(&fields[i].1)?.0;
                pos=i+1;
            }
            2=>{
                let refs:Vec<_>=fields.iter().zip(&ids).map(|((name,_),id)|(name.as_str(),TypesId(*id))).collect();
                created=l.b.record(name,&refs).0;
            }
            _=>panic!("bad type request")
        }
    }
}

fn append(asm:&mut Asm,op:u32,arg:u32){
    let mut fragment=[0;9];
    let n=cl_ffi::cl_expr_static_emit(op,u64::from(arg),&mut fragment).unwrap();
    asm.expressions_append(&fragment[..n as usize]);
}

pub(crate) fn emit_zero(l:&mut Lowerer<'_>,asm:&mut Asm,ty:&Ty)->Result<(),LowerError>{
    let (types,mut rows)=l.expressions_types(ty);
    for (i,t) in types.iter().enumerate(){
        rows[3*i]=match t {
            Ty::Number=>0, Ty::Id(_,IdCarrier::Number)=>1, Ty::String=>2,
            Ty::Id(_,IdCarrier::String)=>3, Ty::Enum(_)=>4, Ty::Bool=>5, Ty::Option(_)=>6,
            Ty::List(_)=>7, Ty::BoundedList(..)=>8, Ty::Record(_)=>9, Ty::TaggedEnum(_)=>10,
            Ty::Action(_)=>11, Ty::Unknown=>12, Ty::Unit=>13,
        };
    }
    let mut requests=vec![0;types.len()];
    let size=loop {
        let r=cl_ffi::cl_expr_zero_plan(&rows,&mut requests).unwrap();
        match r>>32 {0=>break r as usize,1=>requests.resize(crate::expr::grow_projection(requests.len()),0),_=>panic!("cyclic zero")}
    };
    for request in &requests[..size] {
        let t=&types[*request as u32 as usize];
        match (request>>32,t) {
            (2,Ty::Enum(names))=>append(asm,2,l.b.str(names.first().map_or("",String::as_str)).0),
            (2,_)=>append(asm,2,l.b.str("").0),
            (61,Ty::TaggedEnum(name))=>append(asm,13,enum_ty_id(l,name)?.0),
            (13,_)=>append(asm,13,l.ty_id(t)?.0),
            (op,_)=>append(asm,op as u32,0),
        }
    }
    Ok(())
}

pub(crate) fn compile_variant(l:&mut Lowerer<'_>,asm:&mut Asm,enum_name:&str,variant:&str,args:&[Expr],span:Span,
    LocalScope{scope,locals}:LocalScope<'_>)->Result<Ty,LowerError>{
    let Some(variants)=l.types.shapes.tagged_enums.get(enum_name).cloned() else {
        return err("lower-unknown-enum",format!("unknown enum `{enum_name}`"),span)
    };
    let mut names=vec![];
    let mut widths=vec![];
    let mut fields=vec![];
    for (name,payload) in &variants {
        names.extend_from_slice(name.as_bytes());
        widths.extend([u32::try_from(names.len()).expect("projection exceeds u32"),u32::try_from(payload.len()).expect("projection exceeds u32")]);
        fields.extend(payload.iter().map(|(_,ty)|ty));
    }
    let mut pairs=vec![0;2*fields.len()];
    let n=cl_ffi::cl_expr_variant_plan(&names,variant.as_bytes(),&widths,u32::try_from(args.len()).expect("projection exceeds u32"),&mut pairs).unwrap();
    append(asm,2,l.b.str(variant).0);
    for pair in pairs[..n as usize].chunks_exact(2){
        let want=fields[pair[0] as usize];
        match pair[1] {
            u32::MAX=>emit_zero(l,asm,want)?,
            i=>coerce_id_after(l,asm,&args[i as usize],scope,locals,want)?,
        }
    }
    append(asm,13,enum_ty_id(l,enum_name)?.0);
    Ok(Ty::TaggedEnum(enum_name.into()))
}

fn coerce_id_after(l:&mut Lowerer<'_>,asm:&mut Asm,arg:&Expr,scope:&Scope,locals:&mut u16,want:&Ty)->Result<(),LowerError>{
    let have=compile(l,asm,arg,scope,locals)?;
    coerce_id(asm,&have,want);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn compile_match(l:&mut Lowerer<'_>,asm:&mut Asm,e:&Expr,subject:&Expr,
    outcome:Option<&contract_syntax::ast::vnext::OutcomeSubject>,arms:&[EnumMatchArm],span:Span,
    LocalScope{scope,locals}:LocalScope<'_>)->Result<Ty,LowerError>{
    use crate::match_view as mv;
    let mut frame=[0;3];
    let mut kind=None;
    let mut want=None;
    let mut slot=None;
    let mut end=None;
    let mut next=None;
    let mut inner=scope.clone();
    let mut bindings=vec![];
    let mut entries=vec![];
    let mut body=Ty::Unknown;
    let mut result=Ty::Unknown;
    let mut unified=false;
    loop {
        let arm=frame[1] as usize;
        let step=cl_ffi::cl_expr_match_step(&mut frame,u32::try_from(arms.len()).expect("projection exceeds u32"),u32::try_from(bindings.len()).expect("projection exceeds u32"),
            outcome.is_some(),want.is_some(),unified).unwrap();
        match step>>32 {
            1=>kind=Some(mv::classify_subject(l,subject,outcome,scope,span)?),
            2=>want=contract_types::infer(e,scope,&l.types.shapes).ok(),
            3=>{compile(l,asm,subject,scope,locals)?;}
            4=>{asm.bind_local();slot=Some(crate::next_local(locals,subject.span())?);}
            5=>end=Some(asm.label()),
            6=>next=Some(asm.label()),
            7=>{
                mv::emit_pattern_cond(l,asm,kind.as_ref().unwrap(),&arms[arm].pattern,scope,locals,
                    &mut |_,asm,_,_| {if let Some(i)=slot {asm.load_local(i);} Ok(())})?;
                asm.jump_if_false(next.unwrap());
            }
            8=>{
                bindings=mv::resolve_arm_bindings(l,kind.as_ref().unwrap(),&arms[arm].pattern,arms[arm].span)?;
                inner=scope.clone();
            }
            9=>{
                let (name,ty,src)=&bindings[step as u32 as usize];
                mv::emit_arm_binding_value(l,asm,src,ty,scope,locals,
                    &mut |_,asm,_,_| {if let Some(i)=slot {asm.load_local(i);} Ok(())})?;
                asm.bind_local();
                let i=crate::next_local(locals,arms[arm].span)?;
                entries.push((name.clone(),Ref::Local(i.into()),ty.clone()));
            }
            10=>inner.push(std::mem::take(&mut entries)),
            11=>body=compile(l,asm,&arms[arm].body,&inner,locals)?,
            12=>coerce_id(asm,&body,want.as_ref().unwrap()),
            13=>{
                let folded=result.unify(&body);
                unified=folded.is_some();
                if let Some(ty)=folded {result=ty;}
            }
            14=>result=body.clone(),
            15|18=>{*locals-=1;asm.drop_local();}
            16=>{asm.jump(end.unwrap()).place(next.unwrap());}
            17=>{asm.place(end.unwrap());}
            19=>return Ok(want.unwrap()),
            20=>return Ok(result),
            _=>panic!("invalid match request")
        }
    }
}

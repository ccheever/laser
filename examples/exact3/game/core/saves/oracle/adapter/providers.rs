// Specialize on the actual registered Rust type. A custom Data codec can
// declare a scalar shape while assigning a different meaning to its bytes.
fn saved_calls<G:Game>()->Calls {
    use std::any::TypeId;
    let mut calls=Calls::of::<G>();
    let id=TypeId::of::<G::Args>();
    macro_rules! bind {
        ($ty:ty,$tag:literal) => {
            if id==TypeId::of::<$ty>() { calls.args=decode_scalar::<$tag>; }
        }
    }
    bind!((),0);
    bind!(bool,1);
    bind!(u32,2);
    bind!(u64,3);
    bind!(f32,4);
    bind!(f64,5);
    calls
}

fn decode_scalar<const TAG:u32>(bytes:&[u8],_:&Wire)->Result<Rc<dyn std::any::Any>,DecodeError> {
    let mut reason=[0;64];
    let row=crate::ks::gc_saves_scalar(TAG,bytes,&mut reason).unwrap();
    let at=row.at as usize;
    if row.code==1 {return Err(DecodeError::End{at})}
    if row.code==2 {
        // DecodeError borrows a static label. Project the diagnostic from
        // gc_wire_reason back onto the two labels permitted by this codec.
        let what=if reason[..row.length as usize].ends_with(b"a bool") {"a bool"} else {"the end of the value"};
        return Err(DecodeError::Invalid{at,what})
    }
    assert_eq!(row.code,0);
    let value:Rc<dyn std::any::Any>=match TAG {
        0=>Rc::new(()),
        1=>Rc::new(row.bits!=0),
        2=>Rc::new(row.bits as u32),
        3=>Rc::new(row.bits),
        4=>Rc::new(f32::from_bits(row.bits as u32)),
        5=>Rc::new(f64::from_bits(row.bits)),
        _=>unreachable!(),
    };
    Ok(value)
}

fn encode_saved(calls:Calls,args:&dyn std::any::Any,w:&mut Writer) {
    let (tag,bits)=if args.is::<()>() {(0,0)}
        else if let Some(x)=args.downcast_ref::<bool>() {(1,u64::from(*x))}
        else if let Some(x)=args.downcast_ref::<u32>() {(2,u64::from(*x))}
        else if let Some(x)=args.downcast_ref::<u64>() {(3,*x)}
        else if let Some(x)=args.downcast_ref::<f32>() {(4,u64::from(x.to_bits()))}
        else if let Some(x)=args.downcast_ref::<f64>() {(5,x.to_bits())}
        else {return (calls.encode_args)(args,w)};
    let mut dst=[0;8];
    let n=crate::ks::gc_saves_scalar_bytes(tag,bits,&mut dst).unwrap();
    assert_ne!(n,u32::MAX);
    w.raw(&dst[..n as usize]);
}

// The closed registrations cover four exact layout/list combinations.
// Keep game callbacks for every other registration, including lookalikes
// with different list IDs, counts, tick rates or page sizes.
#[track_caller]
fn registered_bytes(ty:&Shape,schema:&Schema,dst:&mut [u8])->usize {
    let game=match ty {
        Shape::Array(item,0) if matches!(**item,Shape::U8)=>0,
        Shape::U32=>1,
        Shape::Record(r) if r.id==crate::data::fnv1a(b"content-test.Args") && r.fields.len()==1
            && r.fields[0].tag==0 && matches!(r.fields[0].shape,Shape::U32) && r.fields[0].default.is_none()=>2,
        Shape::Bool=>3,
        _=>return 0,
    };
    let reg=&schema.registration;
    if reg.lists.len()>2 {return 0}
    let mut lists=[0;8];
    for (row,list) in lists.chunks_exact_mut(4).zip(&reg.lists) {
        row.copy_from_slice(&[list.id.0,list.columns.len() as u64,list.looks.len() as u64,list.resources.len() as u64]);
    }
    let name=reg.lists.get(1).map_or("",|list|list.name);
    let n=crate::ks::gc_saves_registered(game,reg.hz,reg.page_rows.try_into().unwrap_or(u32::MAX),
        name.as_bytes(),&lists[..4*reg.lists.len()],dst).unwrap();
    assert_ne!(n,u32::MAX);
    n as usize
}

#[track_caller]
fn active_shape(calls:Calls,schema:&Schema)->Shape {
    let current=(calls.args_shape)();
    let mut dst=[0;32];
    let n=registered_bytes(&current,schema,&mut dst);
    if n==0 {return current}
    let mut r=Reader::new(&dst[..n]);
    let mut expected=Shape::decode(&mut r).expect("registered argument shape");
    r.finish().unwrap();
    // Field names are build metadata, absent from the shape on disk.
    if let (Shape::Record(source),Shape::Record(target))=(&current,&mut expected) {
        target.name=source.name;
        for (f,item) in target.fields.iter_mut().zip(&source.fields) {f.name=item.name;}
    }
    expected
}

// Keep the detached World private through every derived column. The
// Tree walk and typed game rebuilds still need their registered owners.
fn rebuild_saved(world:&mut World)->Result<(),LoadError> {
    use crate::hier::{InHierarchy,Links};
    let schema=world.schema.clone();
    world.scratch.begin();
    for (slot,entry) in schema.columns.iter().enumerate() {
        let Some(callback)=entry.rebuild else {continue};
        world.store.clear(slot);
        if entry.id!=InHierarchy::ID {
            callback(world,crate::registry::Cleared::new());
            continue
        }
        let mut entities=Vec::new();
        let mut parents=Vec::new();
        for (e,_) in world.store.query::<&Links>().iter() {
            entities.push((u64::from(e.generation)<<32)|u64::from(e.index));
            parents.push(u8::from(world.parent(e).is_some()));
        }
        let mut dst=Scratch::<u64,32>::new(entities.len());
        let n=crate::ks::gc_saves_members(&entities,&parents,&mut dst).unwrap();
        if n==u32::MAX {return Err(DecodeError::Invalid{at:0,what:"a derived hierarchy column"}.into())}
        for &bits in &dst[..n as usize] {
            world.store.insert(Entity{index:bits as u32,generation:(bits>>32) as u32},InHierarchy);
        }
    }
    world.posed=world.store.revision();
    Ok(())
}

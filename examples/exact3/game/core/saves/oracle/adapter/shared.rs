
// An open game may reuse a published name. Only transport the matching
// wire representation. Never downcast a game value based on its name.
fn hook_bodies(world:&World)->Option<Vec<u32>> {
    if world.capabilities.is_empty() || world.capabilities.len()>6 {return None}
    world.capabilities.iter().map(|cap| Some(match cap.name() {
        "a"=>1,"b"=>2,"boundary-dropper"=>3,"boundary-probe"=>4,"double"=>5,"tally"=>6,
        _=>return None,
    })).collect()
}

fn saved_boundary(world:&mut World) {
    if let Some(bodies)=hook_bodies(world) {
        if let Some(i)=bodies.iter().position(|&b|b==4) {
            if world.schema.registration.capabilities[i].2.is_some() {
                let read=(!world.store.frozen()).then(||world.store.read_only());
                let seen=crate::ks::gc_saves_observe(&bodies,i as u32,world.store.frozen(),world.tick).unwrap();
                drop(read);
                assert_eq!((seen.status,seen.at),(0,1));
                world.tick=seen.word;
            }
        }
    }
    // The Rust hook owns any private log, side effects and unwind guard.
    world.boundary();
}

fn leaf(shape:&Shape)->bool {
    matches!(shape,Shape::Bool|Shape::U8|Shape::U16|Shape::U32|Shape::U64|
        Shape::I8|Shape::I16|Shape::I32|Shape::I64)
}

fn flat(shape:&Shape)->bool {
    leaf(shape) || matches!(shape,Shape::Record(r) if r.fields.len()<=8 && r.fields.iter().all(|f|leaf(&f.shape)))
}

// Fixed stack loans bound the cost of checking even a mutated header.
// The host projects tags and names. K owns graph validation and plans.
struct FlatLoan {
    data:[u8;512],
    len:usize,
}
impl FlatLoan {
    fn new()->Self {Self{data:[0;512],len:0}}
    fn as_bytes(&self)->&[u8] {&self.data[..self.len]}
    fn push(&mut self,bytes:&[u8])->Option<()> {
        self.data.get_mut(self.len..self.len+bytes.len())?.copy_from_slice(bytes);
        self.len+=bytes.len();
        Some(())
    }
    fn text(&mut self,s:&str)->Option<()> {
        self.push(&(s.len() as u32).to_le_bytes())?;
        self.push(s.as_bytes())
    }
    fn scalar(&mut self,s:&Shape)->Option<()> {
        use Shape::*;
        self.push(&[match s {
            Bool=>0,U8=>1,U16=>2,U32=>3,U64=>4,I8=>5,I16=>6,I32=>7,I64=>8,
            Str(_)=>11,_=>return None,
        }])
    }
    fn shape(&mut self,s:&Shape)->Option<()> {
        let Shape::Record(r)=s else {return self.scalar(s)};
        if r.fields.len()>8 {return None}
        self.push(&[15])?;
        self.push(&r.id.to_le_bytes())?;
        self.push(&(r.fields.len() as u32).to_le_bytes())?;
        for f in &r.fields {
            self.push(&f.tag.to_le_bytes())?;
            self.scalar(&f.shape)?;
        }
        Some(())
    }
}

#[track_caller]
fn saved_wire(old:&Shape,now:&Shape,id:u64,wire:&mut Wire)->Result<(),DecodeError> {
    let (mut saved,mut target)=(FlatLoan::new(),FlatLoan::new());
    let (mut names,mut types)=(FlatLoan::new(),FlatLoan::new());
    let mut retired=Vec::new();
    let fits=(|| {
        saved.shape(old)?;
        target.shape(now)?;
        if let Shape::Record(r)=now {
            names.text("")?;
            types.text(r.name)?;
            for f in &r.fields {
                names.text(f.name)?;
                types.text("")?;
            }
            retired.extend(r.retired.0.iter().flat_map(|&t|[0,t]));
        }
        Some(())
    })();
    if fits.is_none() {return old.evolved(now,id,wire)}
    let mut entries=[0;16];
    let plan=crate::ks::gc_saves_wire(id,saved.as_bytes(),target.as_bytes(),names.as_bytes(),
        types.as_bytes(),&retired,&mut entries).unwrap();
    let (ty,tag)=(plan.ty,plan.tag);
    match plan.code {
        0 if plan.planned==0=>Ok(()),
        0=>{
            let Shape::Record(r)=old else {unreachable!()};
            let fields:Vec<_>=entries[..plan.count as usize*2].chunks_exact(2).map(|p|{
                let skip=(p[1]!=u32::MAX).then(||r.fields[p[1] as usize-1].shape.clone());
                crate::data::WireField{tag:p[0],skip}
            }).collect();
            wire.record_fields(ty,&fields)
        }
        3=>Err(DecodeError::UnknownField{ty,tag}),
        7=>Err(DecodeError::Reshaped{ty}),
        _=>old.evolved(now,id,wire),
    }
}

// One-field records have no per-row tags. Never send padding or a
// native reference to the detached journal. An open codec or malformed
// span goes to the store's reader for the original typed diagnostic.
fn column_bytes<'a>(shape:&Shape,id:u64,rows:usize,src:&'a [u8])->Cow<'a,[u8]> {
    let item=match shape {
        Shape::Record(r) if r.fields.len()==1=>&r.fields[0].shape,
        _=>shape,
    };
    let tag=match item {
        Shape::U8|Shape::I8=>1,Shape::Bool=>2,Shape::U32|Shape::I32=>3,
        Shape::U64|Shape::I64=>4,_=>return Cow::Borrowed(src),
    };
    let mut dst=vec![0;src.len()];
    if crate::ks::gc_saves_column(id,rows as u32,tag,src,&mut dst).unwrap() {
        Cow::Owned(dst)
    } else {Cow::Borrowed(src)}
}

fn typed_bytes<'a>(shape:&Shape,src:&'a [u8],dst:&'a mut [u8])->&'a [u8] {
    if flat(shape) && src.len()<=64 {
        let mut wire=FlatLoan::new();
        wire.shape(shape).unwrap();
        let value=&mut dst[..src.len()];
        if crate::ks::gc_saves_typed(wire.as_bytes(),src,value).unwrap()==0 {return value}
    }
    src
}

// The registry lends the list key and the ordinal of each maker. The
// named codec transports only a checked word or empty image. A custom
// factory still constructs its own Rust object and owns its effects.
fn claim_word(schema:&Schema,slot:usize,body:u32,name:&str,word:u64)->u64 {
    use std::sync::atomic::{AtomicU64,Ordering};
    static NEXT:AtomicU64=AtomicU64::new(1);
    let list=schema.registration.capabilities[slot].0;
    let key=crate::ks::GcFactoryKey{registration:slot as u64+1,body,listed:u32::from(list.is_some()),list:list.map_or(0,|x|x.0)};
    let world=NEXT.fetch_add(1,Ordering::Relaxed);
    let loan=crate::ks::gc_saves_claim(world,&key,name.as_bytes(),word).unwrap();
    assert_eq!(loan.status,0);
    loan.word
}

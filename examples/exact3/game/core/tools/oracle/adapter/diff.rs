use crate::tools_k::ffi;

fn grow<T:Default+Clone>(buf:&mut Vec<T>){
    let n=buf.len().saturating_mul(2).clamp(128,u32::MAX as usize);
    assert!(n>buf.len());
    buf.resize(n,T::default());
}
fn schema(s:Option<&Shape>)->(Vec<u8>,Vec<u8>) {
    let Some(s)=s else {return (vec![],vec![])};
    let mut w=crate::data::Writer::new();
    s.encode(&mut w);
    (w.as_bytes().to_vec(),crate::tools_k::labels(s))
}
fn text(mut bytes:Vec<u8>,n:u32)->String {
    bytes.truncate(n as _);
    String::from_utf8(bytes).unwrap()
}
fn word(tag:u32,a:u64,b:u64)->String {
    let mut buf=vec![0;100];
    let n=ffi::gc_tools_pair_text(tag,a,b,&mut buf).unwrap();
    text(buf,n)
}
fn compare(a:&[u8],b:&[u8],deep:bool,retained:Option<&dyn Fn(u64)->Option<Difference>>, skipped:&[u64])->Result<Option<Difference>,LoadError>{
    let (mut l,mut r,mut nodes)=(vec![0;96],vec![0;96],vec![0;512]);
    let (mut left,mut right)=(vec![0;128],vec![0;128]);
    let mut resumed=0;
    let pick=loop {
        let p=match (retained.is_some(),skipped.is_empty(),deep) {
            (false,_,true)=>ffi::gc_first_difference(a,b,&mut l,&mut r,&mut nodes,&mut left,&mut right),
            (false,_,false)=>ffi::gc_first_difference_shallow(a,b,&mut l,&mut r,&mut nodes,&mut left,&mut right),
            (true,true,_)=>ffi::gc_sim_first_difference(a,b,resumed,&mut l,&mut r,&mut nodes,&mut left,&mut right),
            (true,false,_)=>ffi::gc_sim_first_difference_except(a,b,resumed,skipped,&mut l,&mut r,&mut nodes,&mut left,&mut right),
        }.unwrap();
        match p.status {
            0=>break p,
            12=>{grow(&mut l);grow(&mut r);}
            13=>grow(&mut nodes),
            14=>{grow(&mut left);grow(&mut right);}
            15=>{
                if let Some(found)=retained.unwrap()(p.id){return Ok(Some(found));}
                resumed=p.index+1;
            }
            _=>{
                Parsed::read(if p.side==1 {a} else {b})?;
                panic!("unexpected K parse refusal {p:?}");
            }
        }
    };
    if pick.section==0 {return Ok(None);}
    let (pa,pb)=(Parsed::read(a)?,Parsed::read(b)?);
    let i=pick.index as usize;
    let section=match pick.section {
        1=>return Ok(Some(Difference::at(Section::Identity,word(1,pa.identity.logic,pa.identity.content),word(1,pb.identity.logic,pb.identity.content)))),
        2=>return Ok(Some(Difference::at(Section::Schema,"\"one schema\"","\"another schema\""))),
        3=>return Ok(Some(Difference::at(Section::Clock,word(3,pa.tick,pa.seed),word(3,pb.tick,pb.seed)))),
        4=>Section::Arguments,
        5=>Section::ContentArguments,
        6=>Section::Allocator,
        7=>Section::Component(pick.id),
        8=>{
            if let Some(d)=pa.resources[i].digest {
                return Ok(Some(Difference::at(Section::Resource(pick.id),word(8,d,0),word(8,pb.resources[i].digest.unwrap(),0))));
            }
            Section::Resource(pick.id)
        }
        9=>Section::Input,
        10=>Section::Messages,
        11=>Section::Cues,
        12=>return Ok(Some(Difference::at(Section::Emitted,word(12,pa.digest,0),word(12,pb.digest,0)))),
        13=>{
            let (ax,x)=pa.capabilities.get(i).copied().unwrap_or_default();
            let (by,y)=pb.capabilities.get(i).copied().unwrap_or_default();
            let name=if pick.id==2 {by}else{ax};
            let n=ffi::gc_tools_cap_text(pick.id as _,x,y,&mut left,&mut right).unwrap();
            return Ok(Some(Difference::at(Section::Capability(name.into()),text(left,n as _),text(right,(n>>32) as _))));
        }
        _=>unreachable!(),
    };
    if !pick.deep && pick.section!=6 {return Ok(Some(Difference::at(section,"differs","differs")));}
    let (shape,x,y):(Option<Shape>,&[u8],&[u8])=match pick.section {
        4=>(Some(pa.args_shape.clone()),pa.args,pb.args),
        5=>(Some(pa.args_shape.clone()),pa.content_args,pb.content_args),
        6=>(None,pa.allocator,pb.allocator),
        7=>(Some(pa.columns[i].shape().clone()),&pa.column_rows[i],&pb.column_rows[i]),
        8=>(Some(Shape::Option(Box::new(pa.resources[i].shape().clone()))),&pa.resource_values[i],&pb.resource_values[i]),
        9=>(Some(Pending::shape()),pa.input,pb.input),
        10=>(Some(Vec::<Message>::shape()),pa.messages,pb.messages),
        11=>(Some(Vec::<Cue>::shape()),pa.cues,pb.cues),
        _=>unreachable!(),
    };
    let (wire,names)=schema(shape.as_ref());
    nodes.resize(wire.len()*8,0);
    let mut path=vec![0;200];
    let value=loop {
        let v=match pick.section {
            6=>ffi::gc_tools_allocator(x,y,pick.deep,&mut left,&mut right,&mut path),
            7=>ffi::gc_tools_column(&wire,x,y,pa.allocator,&mut nodes,&mut left,&mut right,&mut path),
            _=>ffi::gc_tools_value(&wire,&names,x,y,&mut nodes,&mut left,&mut right,&mut path),
        }.unwrap();
        if v.code!=8 {break v;}
        grow(&mut left); grow(&mut right);
    };
    let at=value.at as usize;
    match value.code {
        0=>{},
        1=>return Err(DecodeError::End{at}.into()),
        5=>return Err(DecodeError::UnknownVariant{ty:value.ty,tag:value.tag}.into()),
        2=>{
            let what=match value.why {
                1=>"a bool",2=>"a length within the bytes",3=>"a count within the bytes",
                4=>"UTF-8",10=>"a count the bytes that remain can hold",_=>panic!("{value:?}"),
            };
            return Err(DecodeError::Invalid{at,what}.into());
        }
        _=>panic!("{value:?}"),
    }
    if value.depth==u32::MAX {
        if pick.section==9 {
            if let Some((x,y))=pointer_difference(&pa,&pb)? {return Ok(Some(Difference::at(section,x,y)));}
        }
        if pick.section==6 || pick.section==7 {return Ok(Some(Difference::at(section,"differs","differs")));}
        return Ok(Some(Difference::at(section,"these bytes","other bytes")));
    }
    path.truncate(value.depth as _);
    let entity=value.entity.then_some(Entity{index:value.index,generation:value.generation});
    Ok(Some(Difference{entity,field:path,..Difference::at(section,text(left,value.x),text(right,value.y))}))
}

fn pointer_difference(a:&Parsed<'_>,b:&Parsed<'_>)->Result<Option<(String,String)>,DecodeError>{
    fn pairs<T:PartialEq>(x:&[T],y:&[T])->Vec<u8>{
        (0..x.len().max(y.len())).map(|i|u8::from(x.get(i)==y.get(i))).collect()
    }
    fn show<T:std::fmt::Debug>(x:&[T],y:&[T],i:usize)->(String,String){
        let text=|v:&[T]|v.get(i).map_or_else(||"absent".into(),|row|format!("{row:?}"));
        (text(x),text(y))
    }
    let (_,x,p)=Pending::read(a.input,a.version)?;
    let (_,y,q)=Pending::read(b.input,b.version)?;
    #[cfg(exact_game_two_contacts)]
    let slots=pairs(&p.slots,&q.slots);
    #[cfg(not(exact_game_two_contacts))]
    let slots=vec![];
    let pick=ffi::gc_tools_pointer(&pairs(&x,&y),&pairs(&p.primary,&q.primary),&slots).unwrap();
    let i=pick as u32 as usize;
    Ok(match pick>>32 {
        0=>Some(show(&x,&y,i)),
        1=>Some(show(&p.primary,&q.primary,i)),
        #[cfg(exact_game_two_contacts)]
        2=>Some(show(&p.slots,&q.slots,i)),
        _=>None,
    })
}

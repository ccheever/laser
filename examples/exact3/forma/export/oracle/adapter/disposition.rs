    let bits=|p:&Planned|->u8{
        let (tag,dial,reason)=match p{
            Planned::Report(..)=>(0,false,true),
            Planned::Unchanged=>(1,false,false),
            Planned::Kind(..)=>(2,false,false),
            Planned::Colour{dial,why,..}=>(3,dial.is_some(),why.is_some()),
            _=>unreachable!()
        };
        tag | (u8::from(dial)<<2) | (u8::from(reason)<<3)
    };
    let flags=planned.iter().map(bits).collect::<Vec<_>>();
    let single=alone.into_iter().map(|i|u32::try_from(i).unwrap()).collect::<Vec<_>>();
    let mut route=vec![0;3*flags.len()];
    let reports=laser_forma::forma_export_schedule(u32::try_from(unmapped.len()).unwrap(),&flags,&single,&mut route).unwrap();
    assert_ne!(reports,u32::MAX);

    for (i,(name,p)) in names.iter().zip(&planned).enumerate(){
        match (route[3*i],p){
            (1,Planned::Colour{why:Some((b,w)),..})|(1,Planned::Report(b,w))=>report(&mut unmapped,name,b,w.clone()),
            (2,_)=>accepted.push((name.clone(),vec![])),
            (3,Planned::Kind(_,ops))|(3,Planned::Colour{ops,..})=>accepted.push((name.clone(),ops.clone())),
            (4,Planned::Colour{dial:Some(c),..})=>{
                dialed.push(c.clone());
            }
            _=>unreachable!()
        }
    }
    assert_eq!(reports as usize,unmapped.len());
    let mut keys=Vec::new();
    for c in &dialed{
        let key=c.token().as_bytes();
        keys.extend(u32::try_from(key.len()).unwrap().to_le_bytes());
        keys.extend(key);
    }
    let mut slots=vec![0;3*(2*dialed.len()+1)];
    let n=laser_forma::forma_export_places(&keys,&route,&mut slots).unwrap();
    assert_eq!(n as usize,dialed.len());
    let place=|key:&str|{
        let id=laser_forma::forma_export_place(&keys,key.as_bytes(),&slots).unwrap();
        usize::try_from(id.checked_sub(1).unwrap()).unwrap()
    };
    let disposition=|p:&Planned,literal:bool|{
        let b=bits(p);
        laser_forma::forma_export_disposition((b&3) as u32,b&4!=0,b&8!=0,literal).unwrap()
    };

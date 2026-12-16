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
    let single=alone.into_iter().map(|i|i as u32).collect::<Vec<_>>();
    let mut route=vec![0;3*flags.len()];
    let reports=laser_forma::forma_export_schedule(unmapped.len() as u32,&flags,&single,&mut route).unwrap();
    assert_ne!(reports,u32::MAX);
    let mut candidates=Vec::new();
    for (i,(name,p)) in names.iter().zip(&planned).enumerate(){
        match (route[3*i],p){
            (1,Planned::Colour{why:Some((b,w)),..})|(1,Planned::Report(b,w))=>report(&mut unmapped,name,b,w.clone()),
            (2,_)=>accepted.push((name.clone(),vec![])),
            (3,Planned::Kind(_,ops))|(3,Planned::Colour{ops,..})=>accepted.push((name.clone(),ops.clone())),
            (4,Planned::Colour{dial:Some(c),..})=>{
                candidates.push(i);
                dialed.push(c.clone());
            }
            _=>unreachable!()
        }
    }
    assert_eq!(reports as usize,unmapped.len());
    let keys=dialed.iter().map(|c|c.token().to_string()).collect::<Vec<_>>();
    let spelling=keys.iter().map(String::as_str).collect::<Vec<_>>();
    let place=spelling.iter().copied().zip(crate::export_dials::directory(&spelling,&spelling,true))
        .map(|(key,id)|(key,candidates[id-1])).collect::<HashMap<_,_>>();
    let disposition=|p:&Planned,literal:bool|{
        let b=bits(p);
        laser_forma::forma_export_disposition((b&3) as u32,b&4!=0,b&8!=0,literal).unwrap()
    };

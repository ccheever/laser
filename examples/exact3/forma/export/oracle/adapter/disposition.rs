    let disposition=|p:&Planned,literal:bool|{
        let (tag,dial,reason)=match p{
            Planned::Report(..)=>(0,false,true),
            Planned::Unchanged=>(1,false,false),
            Planned::Kind(..)=>(2,false,false),
            Planned::Colour{dial,why,..}=>(3,dial.is_some(),why.is_some()),
            _=>unreachable!()
        };
        laser_forma::forma_export_disposition(tag,dial,reason,literal).unwrap()
    };
    for (i,(name,p)) in names.iter().zip(&planned).enumerate(){
        match (disposition(p,false),p){
            (1,Planned::Colour{why:Some((b,w)),..})|(1,Planned::Report(b,w))=>report(&mut unmapped,name,b,w.clone()),
            (2,_)=>accepted.push((name.clone(),vec![])),
            (3,Planned::Kind(_,ops))|(3,Planned::Colour{ops,..})=>accepted.push((name.clone(),ops.clone())),
            (4,Planned::Colour{dial:Some(c),..})=>{
                place.insert(c.token().to_string(),(i,unmapped.len(),name.clone()));
                dialed.push(c.clone());
            }
            _=>unreachable!()
        }
    }

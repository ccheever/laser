fn baseline_error(stage:u32,message:&str)->String{
    let raw=refs::receive(|dst|laser_forma::forma_export_baseline_error(stage,message.as_bytes(),dst).unwrap());
    String::from_utf8(raw).unwrap()
}
fn baseline_for(incoming:&Value,explicit:Option<&Value>,kept:&[String],fresh:&str)->Result<Value,String>{
    let s=refs::tape(incoming);
    let provided=explicit.map(refs::tape).unwrap_or_default();
    let current=crate::import::read_json(fresh,false);
    let mut rows=vec![];
    let mut positions=vec![];
    if explicit.is_none(){
        for tape in kept.iter().map(|b|crate::import::read_json(b,false)).chain([current.clone()]){
            rows.extend((u32::try_from(tape.len()).unwrap()).to_le_bytes());
            positions.push(rows.len());
            rows.extend(tape)
        }
    }
    let mut left=vec![0;256];
    let mut right=vec![0;256];
    let buf=refs::receive(|dst|{
        let n=laser_forma::forma_export_choose(&s,&provided,&current,&rows,&mut left,&mut right,dst).unwrap();
        if n==u32::MAX{let size=(left.len()*2).min(u32::MAX as usize);left.resize(size,0);right.resize(size,0)}
        n
    });
    let mut v=crate::View(&buf);
    let i=v.word() as usize;
    if i==0{return Err(String::from_utf8(v.0.to_vec()).unwrap())}
    if let Some(b)=explicit{return Ok(b.clone())}
    let tape=&rows[positions[i-1]..];
    if tape[..4]!=[0;4]{
        let len=u32::from_le_bytes(rows[positions[i-1]-4..positions[i-1]].try_into().unwrap()) as usize;
        return Err(baseline_error(2,std::str::from_utf8(&tape[4..len]).unwrap()))
    }
    Ok(crate::import::json_at(tape,&mut 4))
}

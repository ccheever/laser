use crate::{timer_k as k,timer_inputs as inputs,timer_common::output,plan::Plan};
use exact_plan::ResourcesRow;
use std::collections::BTreeSet;
pub(crate) const SOURCE:&str="exactTime";

pub(crate) fn admit(plan:&Plan,r:&ResourcesRow)->Result<(),String>{
    let (data,text)=inputs::admit(plan,r);
    output(|d,s|k::web_wall_time_admit(&data,text.as_bytes(),d,s)).map(drop)
}

pub(crate) fn reads<'a>(plan:&'a Plan)->&'a BTreeSet<String>{
    plan.facts.wall_fields.get_or_init(||{
        let (mut fields,mut text)=(vec![],String::new());
        inputs::declarations(plan,&mut fields,&mut text);
        let mut ids=vec![0;fields.len()/5];
        let count=k::web_wall_time_reads(&inputs::all(plan),&fields,text.as_bytes(),&mut ids).unwrap();
        ids[..usize::try_from(count).unwrap()].iter().map(|&i|{
            let at=i as usize*5;
            text[fields[at+3] as usize..fields[at+4] as usize].to_owned()
        }).collect()
    })
}

pub(crate) fn row(plan:&Plan,r:&ResourcesRow,offset:usize)->Result<String,String>{
    admit(plan,r)?;
    let (data,text)=inputs::row(plan,r,offset)?;
    output(|d,s|k::web_wall_time_emit_wide((offset>>32) as u32,&data,text.as_bytes(),d,s))
}
pub(crate) fn sample(plan:&Plan)->String {
    let (data,text)=inputs::sample(plan,false);
    output(|d,_|k::web_wall_time_sample(plan.facts.development.into(),&data,text.as_bytes(),d)).unwrap()
}
pub(crate) fn events(plan:&Plan)->Option<String> {
    let (data,text)=inputs::sample(plan,true);
    let result=output(|d,_|k::web_wall_time_events(plan.facts.development.into(),&data,text.as_bytes(),d)).unwrap();
    (!result.is_empty()).then_some(result)
}

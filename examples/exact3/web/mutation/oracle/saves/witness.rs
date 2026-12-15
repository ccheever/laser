use super::saves_product::Scenario;
fn scenario(s:&Scenario)->[k::WebMutationScenario;1]{
    [k::WebMutationScenario{
        count:s.count.try_into().unwrap(),sends:s.sends.try_into().unwrap(),
        trap:s.trap as u32,reverse:s.reverse as u32,first:s.outcomes[0] as u32,second:s.outcomes[1] as u32,
        assign:s.assign as u32,deferred:s.deferred as u32,gap:s.gap as u32,refresh:s.refresh as u32,
        input:s.input as u32,hide:s.hide as u32,bound:s.bound.try_into().unwrap(),
        separate:s.separate as u32,continuation:s.continuation as u32,automatic:s.automatic as u32,
    }]
}
pub(super) fn check_blocking(s:&Scenario){
    let got=k::web_mutation_blocking(&scenario(s),s.mode.as_bytes(),s.case.as_bytes()).unwrap();
    assert_eq!(got,super::saves::blocking(s) as i64,"{}",s.name);
}
#[test]
fn mutation_save_support(){
    let rows=super::saves_product::candidates();
    let mut blocking=0;
    for s in &rows {
        let want=super::saves::blocking(s);
        let got=k::web_mutation_blocking(&scenario(s),s.mode.as_bytes(),s.case.as_bytes()).unwrap();
        assert_eq!(got,want as i64,"{}",s.name);
        blocking+=want as usize;
    }
    let mut dst=[0;256];
    let mut ticket=u64::MAX;
    let mut replies=0;
    for outcome in 0..=u16::MAX {
        for list in [false,true] {
            let reply=super::saves::reply(outcome,list,ticket);
            let n=k::web_mutation_saved_reply(outcome as u32,list as u8,ticket,&mut dst).unwrap();
            assert_eq!(&dst[..n as usize],reply.to_string().as_bytes(),"{outcome} {list} {ticket}");
            replies+=1;
            ticket=ticket.wrapping_mul(6364136223846793005).wrapping_add(1);
        }
    }
    println!("mutation_support {} {blocking} {replies}",rows.len());
}

#[test]
fn mutation_product(){
    use super::saves_product as product;
    let all=product::candidates();
    let selected=product::product();
    let table:serde_json::Value=serde_json::from_str(include_str!("../../apps/web-fixture/saves/histories.json")).unwrap();
    let spans:Vec<[u32;2]>=serde_json::from_value(table["ranges"].clone()).unwrap();
    let ranges:Vec<_>=spans.iter().map(|&[begin,end]|k::WebMutationRange{begin,end}).collect();
    let mut indices=vec![0;all.len()];
    let count=k::web_mutation_product(all.len() as u32,&ranges,&mut indices).unwrap();
    assert_eq!(count,selected.len() as i64);
    for (s,i) in selected.iter().zip(indices){
        assert_eq!(serde_json::to_value(s).unwrap(),serde_json::to_value(&all[i as usize]).unwrap());
    }
    let mut refusals=0;
    let mut dst=[0;128];
    for s in &all {
        let expected=product::refusal(s);
        let n=k::web_mutation_refusal(&scenario(s),s.case.as_bytes(),&mut dst).unwrap();
        assert_eq!(expected.unwrap_or("").as_bytes(),&dst[..n as usize],"{}",s.name);
        refusals+=expected.is_some() as usize;
    }
    println!("mutation_product {} {} {} {}",all.len(),count,ranges.len(),refusals);
}

use crate::bridge::{error,finish,span,try_put,count};
use crate::k;

const NIL:u64=u64::MAX;

fn pack_node(n:&ProjectedNode, data:&mut Vec<u8>, t:&mut Vec<u64>)->Result<(),WireError> {
    let mut a=[NIL;29];
    a[0]=n.node_idx as _;
    a[1]=n.parent_idx.map_or(NIL,u64::from);
    a[2]=n.slot_id.slot as _;
    a[3]=n.slot_id.generation as _;
    a[4]=n.kind as _;
    a[5]=try_put(data,n.semantic_tag.as_bytes())?;
    a[6]=n.style as _;
    a[7]=try_put(data,n.text.as_bytes())?;
    for (i,v) in [(8,&n.label),(9,&n.value),(12,&n.placeholder),(13,&n.aria_label)] {
        if let Some(s)=v { a[i]=try_put(data,s.as_bytes())?; }
    }
    a[28]=0;
    for (bit,(i,v)) in [(10,n.number_value),(15,n.min),(16,n.max),(17,n.step)].into_iter().enumerate() {
        if let Some(f)=v {a[i]=f.to_bits(); a[28]|=1<<bit;}
    }
    a[11]=n.bool_value.map_or(NIL,u64::from);
    a[14]=n.bound_cell.map_or(NIL,u64::from);
    if let Some((c,s))=&n.island {
        a[18]=try_put(data,c.as_bytes())?;
        a[19]=try_put(data,s.as_bytes())?;
    }
    if let Some(ch)=n.chart {
        a[20]=ch.mark.into();
        a[21]=ch.series_idx.into();
        a[22]=ch.fmt as _;
        a[23]=ch.series_hash;
    }
    a[24]=n.chart_index.map_or(NIL,u64::from);
    match &n.action {
        ProjectedAction::None=>a[25]=0,
        ProjectedAction::Local{assignment_count,emit_action}=>{
            a[25]=1;
            a[26]=u64::try_from(*assignment_count).map_err(|_|WireError::BudgetExceeded)?;
            if let Some(s)=emit_action {a[27]=try_put(data,s.as_bytes())?;}
        }
        ProjectedAction::ServerAction{action_name}=>{
            a[25]=2;
            a[27]=try_put(data,action_name.as_bytes())?;
        }
    }
    t.extend(a);
    Ok(())
}
pub(crate) fn pack(sc:&ProjectedScene,data:&mut Vec<u8>)->Result<Vec<u64>,WireError>{
    count(sc.nodes.len().checked_mul(29).and_then(|n|n.checked_add(4)).ok_or(WireError::BudgetExceeded)?)?;
    let mut words=vec![sc.arena_id.0 as u64,try_put(data,sc.profile.as_bytes())?,sc.skeleton_id,sc.revision as u64];
    for n in &sc.nodes { pack_node(n,data,&mut words)?; }
    Ok(words)
}
fn string(data:&[u8],s:u64)->String {String::from_utf8(span(data,s).to_vec()).unwrap()}
fn unpack(data:&[u8],a:&[u64])->ProjectedNode {
    let text=|i:usize|(a[i]!=NIL).then(||string(data,a[i]));
    let float=|i:usize,bit:u64|(a[28]&bit!=0).then(||f64::from_bits(a[i]));
    let kind=NodeKind::from_tag(a[4] as _).unwrap();
    ProjectedNode{
        node_idx:a[0] as _,parent_idx:(a[1]!=NIL).then_some(a[1] as _),
        slot_id:SlotId{slot:a[2] as _,generation:a[3] as _},kind,semantic_tag:semantic_tag(kind),style:a[6] as _,
        text:string(data,a[7]),label:text(8),value:text(9),number_value:float(10,1),
        bool_value:(a[11]!=NIL).then_some(a[11]!=0),placeholder:text(12),aria_label:text(13),
        bound_cell:(a[14]!=NIL).then_some(a[14] as _),min:float(15,2),max:float(16,4),step:float(17,8),
        island:(a[18]!=NIL).then(||(text(18).unwrap(),text(19).unwrap())),
        chart:(a[20]!=NIL).then(||ProjectedChartSpec{mark:a[20] as _,series_idx:a[21] as _,fmt:NumFmt::from_tag(a[22] as _).unwrap(),series_hash:a[23]}),
        chart_index:(a[24]!=NIL).then_some(a[24] as _),
        action:match a[25] {
            0=>ProjectedAction::None,
            1=>ProjectedAction::Local{assignment_count:a[26] as _,emit_action:text(27)},
            2=>ProjectedAction::ServerAction{action_name:text(27).unwrap()},
            _=>unreachable!()
        }
    }
}
fn parse(data:&[u8])->Result<(bool,ProjectedScene),WireError> {
    let mut t=vec![0;5+29*4096];
    count(data.len())?;
    let result=k::sh_prj_decode(data,&mut t).unwrap();
    error(result as u32)?;
    let nodes=t[5..].chunks_exact(29).take((result>>32) as usize).map(|a|unpack(data,a)).collect();
    Ok((t[4]==2,ProjectedScene{arena_id:SubArenaId(t[0] as _),profile:["","first_party","sandboxed"][t[1] as usize],
        skeleton_id:t[2],revision:t[3] as _,nodes}))
}
fn encode(sc:&ProjectedScene,prev:Option<&ProjectedScene>,since:u32)->Result<Vec<u8>,WireError> {
    let mut data=vec![];
    count(sc.profile.len())?;
    if sc.nodes.len()>k::sh_limit(sc.profile.as_bytes()).unwrap() as usize {
        return Err(WireError::BudgetExceeded);
    }
    let cur=pack(sc,&mut data)?;
    let cap=25+sc.nodes.len()*128+data.len();
    count(cap)?;
    let mut b=vec![0;cap];
    let old=prev.map(|p|pack(p,&mut data)).transpose()?.unwrap_or_default();
    let result=k::sh_prj_encode(&cur,&old,&data,since,&mut b).unwrap();
    finish(b,result)
}
fn visible(sc:&ProjectedScene)->Vec<String> {
    let mut data=vec![];
    let cur=pack(sc,&mut data).unwrap();
    let mut spans=vec![0;sc.nodes.len()*3];
    let n=k::sh_visible(&cur[4..],&data,&mut spans).unwrap();
    spans[..n as usize].iter().map(|s|string(&data,*s)).collect()
}
fn json(sc:&ProjectedScene)->Vec<u8>{
    let mut data=vec![];
    let cur=pack(sc,&mut data).unwrap();
    let mut buf=vec![0;160+sc.nodes.len()*640+6*data.len()];
    let n=k::sh_json(&cur,&data,&mut buf).unwrap();
    finish(buf,n).unwrap()
}

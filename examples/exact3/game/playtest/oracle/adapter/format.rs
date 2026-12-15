use super::parse::Json;
use crate::{ObserveMask,LookFilter,PlaytestAdapter,PlaytestError,ErrorPhase,PlaytestSession};
use exact_game_core::{Game,ViewId};

pub(super) fn encode_observation(o:&Observation)->String{
    let mut wire=Wire::default();
    wire.observation(o);
    wire.render(0)
}

pub(super) fn encode_advance_with_observe<G:Game,A:PlaytestAdapter<G>>(s:&mut PlaytestSession<G,A>,o:&AdvanceOutcome,inline:Option<(ObserveMask,ViewId)>)->String{
    let obs=inline.map(|(mask,v)|s.observe(mask,&LookFilter::default(),v));
    let mut wire=Wire::default();
    wire.advance(o,obs.as_ref());
    wire.render(1)
}

pub(super) fn encode_owner(owner:&Owner)->String{
    let mut wire=Wire::default();
    wire.owner(owner);
    wire.render(2)
}

pub(super) fn encode_json_scalar(v:Json)->String{
    let mut wire=Wire::default();
    let x=v.t[v.p as usize+1];
    let f=match v.t[v.p as usize]{
        1=>Some(FactValue::Bool(x!=0)),
        2=>Some(FactValue::Int(x as i64)),
        3=>{wire.number(x);return wire.render(4)}
        4=>Some(FactValue::Text(v.text(x).into())),
        _=>None
    };
    wire.fact(f.as_ref());
    wire.render(3)
}

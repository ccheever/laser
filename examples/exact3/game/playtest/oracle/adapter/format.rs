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

pub(super) fn encode_json_scalar(v:&Json)->String{
    let mut wire=Wire::default();
    let f=match v{
        Json::Bool(b)=>Some(FactValue::Bool(*b)),
        Json::Int(n)=>Some(FactValue::Int(*n)),
        Json::Float(n)=>{wire.number(n.to_bits());return wire.render(4)}
        Json::Str(s)=>Some(FactValue::Text(s.clone())),
        _=>None
    };
    wire.fact(f.as_ref());
    wire.render(3)
}

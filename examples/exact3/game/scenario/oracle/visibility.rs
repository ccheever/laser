use exact_game_core::Owner;
use exact_game_render_core::LookReport;
use exact_game_scenario::{ClipEdges, LookTarget, VisibilityVerdict};
fn capture_why(report:&LookReport, target:&LookTarget)->VisibilityVerdict{
    use VisibilityVerdict::*;
    let v=exact_game_scenario::why_invisible(report,target);
    let (code,extra,value) = match &v {
        Visible{area_fraction,..}=>(0,0,*area_fraction),
        RejectedByProducer{..}=>(1,0,0.0),
        ZeroExtent{..}=>(2,0,0.0),
        OffScreen{edges:e,..}=>(3,e.left as u32+2*e.right as u32+4*e.top as u32+8*e.bottom as u32,0.0),
        LikelyOccluded{by,depth_delta,..}=>(4,u32::try_from(report.seen.iter().position(|s|&s.owner==by).unwrap()).unwrap(),*depth_delta),
        AbsentFromReport=>(5,0,0.0),
    };
    let mut row=vec![code];
    row.extend(extra.to_le_bytes());
    row.extend(value.to_le_bytes());
    row.extend(look_frame(report,target));
    record_vector("why",&row);
    v
}
fn why_invisible(report:&LookReport,target:&LookTarget)->VisibilityVerdict{
    let result=capture_why(report,target);
    let mut test=report.clone();
    if let Some(first)=test.seen.first_mut(){
        let target=LookTarget::Entity(match first.owner { Owner::Entity(e)=>e,_=>return result });
        first.placed.rect=[0.0,0.0,100.0,100.0];
        first.placed.depth=0.5;
        test.seen.truncate(2);
        for (layer,depth,right) in [(1,0.3,98.0),(0,0.6,97.99),(0,0.500005,100.0),(0,0.5f32+1e-5,100.0),(0,f32::from_bits((0.5f32+1e-5).to_bits()+1),100.0),(0,0.6,98.0)]{
            test.seen[1].placed=exact_game_render_core::Placed::new([0.0,0.0,right,100.0],depth).layer(layer);
            capture_why(&test,&target);
        }
        test.seen[1].owner=test.seen[0].owner.clone();
        capture_why(&test,&target);
        test.seen[1].placed.depth=0.5;
        capture_why(&test,&target);
        test.seen[0].placed.rect=[-20.0,-20.0,-10.0,-10.0];
        test.seen.truncate(1);
        capture_why(&test,&target);
    }
    result
}

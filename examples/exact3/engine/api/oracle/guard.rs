// Compiled once against the reference and again as a Cargo integration
// target. Only the public API can supply these answers.
use exact_engine_api::*;
use exact_collection_door::{CollectionOp,OriginRefusal,PageRefused,ReplaceRefusal,collection_id};

fn observe() -> String {
    let mut f=ViewportFold::continuous();
    f.rows=5;
    let error=f.validate();
    f.rows=2;
    f.segment_count=2;
    f.segments[1]=SegmentRect::new(-1.,2.,3.,4.);
    let segment=f.segment(0,1);
    let valid=f.segments[1].is_valid();
    let edges=LayoutRegions::some([[1.,2.,3.,4.];5]).edges_or(2,[9.;4]);
    let kind=CollectionOp::Replace{rows:vec![]}.kind();
    let id=collection_id("app","a💡").unwrap();
    let page=PageRefused::DifferentRows.to_string();
    let why=ReplaceRefusal::Port(OriginRefusal::ProductLinks{name:"a💡".into()}).to_string();
    format!("{error:?} {segment:?} {valid} {edges:?} {kind:?} {id} {page} {why}")
}
fn main(){print!("{}",observe())}

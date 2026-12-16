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
    let sample=ViewportSample::default();
    let rectangle=f.segments[1];
    [
        format!("ea_valid_segment {valid}"),
        format!("ea_view_project {rectangle:?}"),
        format!("ea_view_default {:?}",sample.width),
        format!("ea_lookup_edges {edges:?}"),
        format!("ea_lookup_segment {segment:?}"),
        format!("ea_sample_status {error:?}"),
        format!("ea_view_message {error:?}"),
        format!("ea_collection_kind {kind:?}"),
        format!("ea_collection_id {id}"),
        format!("ea_page_message {page}"),
        format!("ea_origin_detail {why}"),
    ].join("\n")
}
fn main(){print!("{}",observe())}

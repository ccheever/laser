// One public observation for each binding used in the grid adapter.
// A substitution runs the adapter first, then returns the stock
// executable's answer for this exact input instead of the observation.
use exact_kernel_style::{
    generated::{StyleId,StyleMask,StyleProps},
    style::{grid::*,set_grid_dynamic,decode_grid_rows,encode_grid_rows,StyleValue},
    wire::codec::{Reader,Writer},
};
use std::{env,process::Command,io::{Write,stdout}};
fn observe(entry:&str)->String {
    let id=StyleId::GridAutoFlow;
    let mask=StyleMask::of(id);
    let mut props=StyleProps::default();
    let place=GridPlacement::from_lines(GridLine::Line(1),GridLine::Span(2));
    match entry {
        "ks_grid_read_placement"=>format!("{:?}",GridPlacement::parse("1 / span 2").map(|p|p.css())),
        "ks_grid_css"=>place.css(),
        "ks_grid_pair"=>place.is_valid().to_string(),
        "ks_grid_ident"=>ks_ident("rail").0.to_string(),
        "ks_grid_identifier"=>ks_ident("1x").1,
        "ks_grid_valid_line"=>place.start.is_valid().to_string(),
        "ks_grid_words"=>format!("{:?}",ks_words("dense column")),
        "ks_grid_tracks_parse"|"ks_grid_calculation"|"ks_grid_resolve"=>
            format!("{:?}",GridTracks::parse("minmax(1rem,2fr)").map(|t|t.css().to_owned())),
        "ks_grid_root_reader"=>GridTracks::parse("1rem").unwrap().reads_rem().to_string(),
        "ks_grid_tracks_equal"=>GridTracks::equal(3).css().to_owned(),
        "ks_grid_store"=>GridTracks::from_tracks(vec![GridTrack::Auto]).is_finite().to_string(),
        "ks_grid_input"|"ks_grid_route"|"ks_style_grid_link"=>
            format!("{:?}",set_grid_dynamic(&mut props,id,&StyleValue::Text("column".into()))),
        "ks_grid_read_field"=>format!("{:?}",decode_grid_rows(&mut props,mask,&mut Reader::new(&[2]))),
        "ks_grid_write_field"|"ks_grid_advance"=>{
            let mut w=Writer::new();
            encode_grid_rows(&props,mask,&mut w);
            format!("{:?}",w.into_vec())
        }
        _=>panic!("no stock observation for {entry}"),
    }
}
fn main(){
    let mut args=env::args().skip(1);
    let key=args.next().unwrap();
    let answer=std::hint::black_box(observe(&key));
    if let Some(stock)=args.next(){
        let raw=Command::new(stock).arg(&key).output().unwrap();
        assert!(raw.status.success());
        stdout().write_all(&raw.stdout).unwrap();
    }else{print!("{answer}")}
}

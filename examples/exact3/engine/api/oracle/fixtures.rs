// Stock helper code is included verbatim from the pinned test sources.
use exact_engine_api::*;
include!(concat!(env!("EA_BUILD"),"/fixture_sources.rs"));
fn literal(bytes:&[u8])->String {
    bytes.iter().map(|c|match c {
        b' '..=b'~' if !matches!(c,b'"'|b'\\') => (*c as char).to_string(),
        _ => format!("\\x{c:02x}")
    }).collect()
}
struct Effect {writes:Vec<()>,released:Vec<()>,cancelled:Vec<()>}

fn main(){
    use exact_scene::text::{AxisOffer,Measurement,StyledPlatform,ResolvedStyle,TextRun,Paragraph};
    let mut index=0;
    for size in [0.,-0.,f32::INFINITY,f32::NEG_INFINITY,f32::NAN,f32::from_bits(1),35.,40.,49.] {
        let style=ResolvedStyle{font_size:size,..ResolvedStyle::initial()};
        let runs=[TextRun::new("a",style),TextRun::new("b",ResolvedStyle::initial())];
        for width in [AxisOffer::Definite(size),AxisOffer::MinContent,AxisOffer::MaxContent] {
            for has in [false,true] {
                let req=Measurement{runs:if has{&runs}else{&[]},paragraph:Paragraph::initial(style),
                    width,height:AxisOffer::MaxContent,exclusions:&[],atoms:Default::default()};
                let m=StyledPlatform::measure(&fixture::Fixed,&req);
                let bits=size.to_bits();
                println!(r#"pub fn test_ea_styled_{index}() -> bool:
	facets no_gc
	let m=ea_styled_metrics(has: {has}, first: f32_from_bits({bits}), definite: {}, offer: f32_from_bits({bits}))
	return f32_to_bits(m.width)=={} and f32_to_bits(m.height)=={} and f32_to_bits(m.baseline)=={}
"#,matches!(width,AxisOffer::Definite(_)),m.width.to_bits(),m.height.to_bits(),m.baseline.to_bits());
                index+=1;
            }
        }
    }
    for i in 0..8 {
        let turn=Effect{writes:vec![();i&1],released:vec![();i&2],cancelled:vec![();i&4]};
        println!(r#"pub fn test_ea_effects_{i}() -> bool:
	facets no_gc, fuel
	var rows: FixedArray[EaEffectCounts,2]=fixed_new()
	rows[1]=EaEffectCounts(writes: {}, released: {}, cancelled: {})
	return ea_fixture_effects(rows.as_slice())=={}
"#,turn.writes.len(),turn.released.len(),turn.cancelled.len(),effects(&turn));
    }
    println!("pub fn test_ea_fingerprints() -> bool:\n\tfacets no_gc, fuel\n\tvar bytes: FixedArray[u8,16]=fixed_new()");
    println!("\tif ea_wanted_hex(hash: 1, edit dst: bytes.as_mut_slice().tail_mut(1)): return false");
    for value in [0,1,u64::MAX,0x0123456789abcdef,0xfedcba9876543210,0x99999aab0f010203] {
        let expected=wanted_hex(&serde_json::json!([null,null,null,value]));
        println!(r#"	if not ea_wanted_hex(hash: {value}, edit dst: bytes.as_mut_slice()): return false
	if base_compare(a: bytes.as_slice(), b: b"{expected}")!=0: return false"#);
    }
    println!("\treturn true\n");
    flight::vectors();
    for (id,field) in private::Field::ALL.into_iter().enumerate(){
        let mut info=CapabilityInfo{ticket:1,session:8,generation:12,owner:17,kind:Kind::OneShot};
        field.alter(&mut info);
        println!(r#"pub fn test_ea_alter_{id}() -> bool:
	facets no_gc
	var info=EaCapabilityInfo(ticket: 1, session: 8, generation: 12, owner: 17, kind: EA_ONE_SHOT, recovery: 0)
	if ea_alter(field: {id}, edit info:)!={}: return false
	return info.session=={} and info.generation=={} and info.owner=={} and info.ticket==1 and info.kind==EA_ONE_SHOT and info.recovery==0
"#,private::refusal(field) as u32,info.session,info.generation,info.owner);
    }
    let before=fixture::Kept{state:"stable".into(),scene:Default::default()};
    let mut changed=before.clone();
    changed.scene.header.revision+=1;
    println!(r#"pub fn test_ea_kept() -> bool:
	facets no_gc, fuel
	var d: FixedArray[u8,48]=fixed_new()
	let original=b"{}"
	let revised=b"{}""#,literal(format!("{:?}",before.scene).as_bytes()),literal(format!("{:?}",changed.scene).as_bytes()));
    for flags in 0..8 {
        let mut after=if flags&1!=0 {changed.clone()} else {before.clone()};
        if flags&2!=0 {after.state.push('!')}
        let next=if flags&1!=0 {"revised"} else {"original"};
        let verdict=if flags&4!=0 {Verdict::Accepted} else {Verdict::OwnerGone};
        let error=fixture::unchanged(&before,&after,verdict).err().unwrap_or_default();
        println!(r#"	if ea_unchanged(before: b"stable", after: b"{}", scene: original, next: {next}, verdict: {}, edit dst: d.as_mut_slice())!={}: return false
	if base_compare(a: d.as_slice().take({}), b: b"{error}")!=0: return false"#,after.state,verdict as u32,error.len(),error.len());
    }
    println!("\treturn true\n");
    println!("pub fn test_ea_responses() -> bool:\n\tfacets no_gc, fuel\n\tvar d: FixedArray[u8,13]=fixed_new()");
    let replies=[0,9,10,99,100,255].map(fixture::response);
    for (id,reply) in replies.into_iter().chain([private::http(),private::number()]).enumerate() {
        let Reply::Response{status:200,headers,body}=reply else {panic!()};
        assert!(headers.is_empty());
        println!(r#"	if ea_response_body(value: {}, number: {}, edit dst: d.as_mut_slice())!={}: return false
	if base_compare(a: d.as_slice().take({}), b: b"{}")!=0: return false"#,
            [0,9,10,99,100,255,9,9][id],id==7,body.len(),body.len(),literal(&body));
    }
    println!("\treturn true\n");
    for (id,size) in [0.,-0.,13.25,72.].into_iter().enumerate() {
        let m=Platform::measure(&fixture::Fixed,"test",size,1.);
        let p=Platform::measure(&private::Fixed,"test",size,1.);
        let bits=|m:Metrics| [m.width,m.height,m.baseline].map(f32::to_bits);
        let [w,h,b]=bits(m);
        assert_eq!([w,h,b],bits(p));
        println!(r#"pub fn test_ea_fixed_{id}() -> bool:
	facets no_gc
	let m=ea_fixed_metrics(f32_from_bits({}))
	return f32_to_bits(m.width)=={w} and f32_to_bits(m.height)=={h} and f32_to_bits(m.baseline)=={b}
"#,size.to_bits());
    }
}

use exact_delivery::*;
use super::literal;
include!("adapter/evolution_packet.rs");

fn range(v: &mut Vec<u8>, r: VersionRange) {
    word(v, r.min_reader_version);
    word(v, r.written_version);
}
fn optional(v: &mut Vec<u8>, r: Option<VersionRange>) {
    word(v, r.is_some() as u32);
    range(v, r.unwrap_or(VersionRange::new(0,0)));
}
fn manifest(v: &mut Vec<u8>, m: &EvolutionManifest) {
    range(v,m.byte_store);
    optional(v,m.game_save);
    word(v,m.collections.len().try_into().unwrap());
    for (name,e) in &m.collections {
        text(v,name);
        word(v,e.sourced as u32);
        v.extend(e.shape_digest.to_le_bytes());
        range(v,e.shape);
        optional(v,e.outbox_ops);
    }
}
fn encode(beta: bool, a: &EvolutionManifest, b: &EvolutionManifest, staged: Option<&EvolutionManifest>) -> Vec<u8> {
    let mut v = vec![0;12];
    v[0] = beta as u8;
    manifest(&mut v, a);
    let at = u32::try_from(v.len()).unwrap();
    v[4..8].copy_from_slice(&at.to_le_bytes());
    manifest(&mut v, b);
    if let Some(m) = staged {
        let at = u32::try_from(v.len()).unwrap();
        v[8..12].copy_from_slice(&at.to_le_bytes());
        manifest(&mut v, m);
    }
    v
}

fn record(beta: bool,a: &EvolutionManifest,b: &EvolutionManifest,bridge: Option<&EvolutionManifest>) -> std::result::Result<OtaEvolutionVerdict,EvolutionRefusal> {
    use EvolutionRefusal::*;
    let result=if beta {exact_delivery::check_beta_ota_evolution(a,b)}
        else {exact_delivery::check_ga_ota_evolution(bridge,a,b)};
    let (code,surface,lo,hi) = match &result {
        Ok(OtaEvolutionVerdict::RollbackSafe) => (0,String::new(),0,0),
        Ok(_) => (1,String::new(),0,0),
        Err(InvalidRange{surface}) => (2,surface.clone(),0,0),
        Err(BetaSourcedCollectionChange{collection}) => (3,format!("collection.{collection}"),0,0),
        Err(RequiresStagedRecovery{surface,recovery_max_reader,candidate_written}) => (4,surface.clone(),*recovery_max_reader,*candidate_written),
        Err(RemovedPersistedSurface{surface}) => (5,surface.clone(),0,0),
    };
    let (part,name)=match surface.as_str() {
        "byte_store"|"" => (0,""), "game_save" => (1,""),
        other => {
            let path=other.strip_prefix("collection.").unwrap();
            if let Some(k)=path.strip_suffix(".shape") {(2,k)}
            else if let Some(k)=path.strip_suffix(".outbox_ops") {(3,k)}
            else {(4,path)}
        }
    };
    println!("del_expect_evolution(s: {},code: {code},part: {part},name: {},lo: {lo},hi: {hi})",literal(&encode(beta,a,b,bridge)),literal(name.as_bytes()));
    result
}
fn beta(a:&EvolutionManifest,b:&EvolutionManifest) -> std::result::Result<OtaEvolutionVerdict,EvolutionRefusal>{
    record(true,a,b,None)
}
fn ga(bridge:Option<&EvolutionManifest>,a:&EvolutionManifest,b:&EvolutionManifest) -> std::result::Result<OtaEvolutionVerdict,EvolutionRefusal>{
    record(false,a,b,bridge)
}
fn safe(disk:u32,lo:u32,hi:u32) -> Option<SafeModeRefusal>{
    let ans=SafeModeRefusal::check_embedded(disk,lo,hi);
    let msg:&str=ans.as_ref().map_or("",|a| &a.remediation);
    println!("del_expect_safe(disk: {disk},lo: {lo},hi: {hi},msg: {})",literal(msg.as_bytes()));
    ans
}

mod cases {
    include!(env!("EVOLUTION_CASES"));
}
pub fn replay(){
    cases::run_all();
    let mut a=EvolutionManifest{collections:Default::default(),byte_store:VersionRange::new(1,2),game_save:None};
    // A compatible pair must still reject an invalid staged reader.
    for min in [0,1,2,3] {
        let mut staged=a.clone();
        staged.byte_store=VersionRange::new(min,2);
        let _=record(false,&a,&a,Some(&staged));
    }
    let mut seed=191u32;
    for i in 0..15 {
        let mut b=a.clone();
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        b.byte_store=VersionRange::new(i%3,seed%5);
        let _=record(i%2==0,&a,&b,None);
        a=b;
    }
    let mut h=PlanFormatContract{format_version:7,core_digest:"abc".into(),admitted_tables_mask:"7fffffffffff".into(),optional_table_digests:Default::default()};
    let mut b=PlanTableRequirements{format_version:7,core_digest:"abc".into(),required_tables_mask:"0".into(),optional_table_digests:Default::default()};
    let plan=|h:&PlanFormatContract,b:&PlanTableRequirements| {
        let (s,at)=contract(h,b);
        let err=exact_delivery::check_plan_format_contract(h,b).err().unwrap_or_default();
        let code= ["plan format version","plan core digest","invalid host","invalid bundle","unadmitted","optional table"]
            .iter().position(|p|err.starts_with(p)).map_or(0,|x|x+1);
        assert!(err.is_empty() || code>0);
        let extra=match code {
            5=>err.split_whitespace().last().unwrap().parse().unwrap(),
            6=>b.optional_table_digests.keys().position(|k|err.starts_with(&format!("optional table {k} "))).unwrap(),
            _=>0,
        };
        println!("del_expect_plan(s: {},bundle: {at},code: {code},extra: {extra},msg: {})",literal(&s),literal(err.as_bytes()));
    };
    for mask in ["","+", "+F", "1", "40000000000001", "80000000000000000000000000000000","100000000000000000000000000000000","gg"] {
        b.required_tables_mask=mask.into();
        plan(&h,&b);
    }
    // The following little-endian count starts with ASCII '+' at 43.
    // It must never extend an empty mask into the next field.
    b.required_tables_mask.clear();
    for n in [42,43,44] {
        b.optional_table_digests=(0..n).map(|i|(i.to_string(),String::new())).collect();
        plan(&h,&b);
    }
    b.optional_table_digests.clear();
    for raw in ["\0\t\n\r\"\\'\x01\x08\x0b\x0c\x1f \x7f", "é\u{80}\u{a0}\u{a1}\u{301}\u{200d}\u{10ffff}💡",
                &"\u{10ffff}".repeat(64), &("a".repeat(54)+"\u{10ffff}"), &"g".repeat(55)] {
        b.required_tables_mask=raw.into();
        plan(&h,&b);
    }
    h.admitted_tables_mask="\n\"猫".into();
    plan(&h,&b);
    h.admitted_tables_mask="z".into();
    plan(&h,&b);
    h.admitted_tables_mask="f".into();
    b.required_tables_mask="2".into();
    b.optional_table_digests.insert("a".into(),"1".into());
    h.optional_table_digests.clone_from(&b.optional_table_digests);
    plan(&h,&b);
    b.optional_table_digests.insert("b".into(),"2".into());
    plan(&h,&b);
    h.optional_table_digests.insert("aa".into(),"3".into());
    h.optional_table_digests.insert("bb".into(),"4".into());
    plan(&h,&b);
    h.optional_table_digests.insert("b".into(),"2".into());
    plan(&h,&b);
    b.optional_table_digests.insert("bb".into(),"wrong".into());
    plan(&h,&b);
    b.optional_table_digests.insert("".into(),"0".into());
    plan(&h,&b);
    b.optional_table_digests.clear();
    b.optional_table_digests.insert("猫".repeat(128),"!".repeat(257));
    plan(&h,&b);
    b.optional_table_digests.clear();
    b.optional_table_digests.insert(String::new(),String::new());
    plan(&h,&b);
    b.core_digest="é".repeat(32);
    h.core_digest="💡".repeat(129);
    plan(&h,&b);
    h.core_digest="abc".into();
    b.core_digest="c".into();
    plan(&h,&b);
    h.format_version=8;
    plan(&h,&b);
    h.format_version=u32::MAX;
    b.format_version=0;
    plan(&h,&b);
}

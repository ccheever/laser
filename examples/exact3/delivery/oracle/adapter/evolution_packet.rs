use crate::packet::*;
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
fn contract(host: &PlanFormatContract, req: &PlanTableRequirements) -> (Vec<u8>,u32) {
    let mut v=vec![];
    let mut bundle=0;
    for (version,core,mask,map) in [
        (host.format_version,&host.core_digest,&host.admitted_tables_mask,&host.optional_table_digests),
        (req.format_version,&req.core_digest,&req.required_tables_mask,&req.optional_table_digests)
    ] {
        bundle = u32::try_from(v.len()).unwrap();
        word(&mut v,version);
        text(&mut v,core);
        text(&mut v,mask);
        word(&mut v,map.len().try_into().unwrap());
        for (k,d) in map {
            text(&mut v,k);
            text(&mut v,d);
        }
    }
    (v,bundle)
}

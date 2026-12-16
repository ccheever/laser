use crate::packet::*;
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

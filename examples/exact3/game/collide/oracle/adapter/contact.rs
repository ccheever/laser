fn contact_key(e:Entity)->u64{((e.index as u64)<<32)|e.generation as u64}
fn contact_rows(list:&[Contact])->Vec<u64>{
    list.iter().flat_map(|c|[contact_key(c.low),contact_key(c.high),c.phase as u64]).collect()
}

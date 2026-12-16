fn contact_key(e:Entity)->u64{((e.index as u64)<<32)|e.generation as u64}
fn contact_rows(list:&[Contact])->Vec<port_ffi::CoTransition>{
    list.iter().map(|c|port_ffi::CoTransition{
        low:contact_key(c.low),high:contact_key(c.high),phase:c.phase as u64
    }).collect()
}

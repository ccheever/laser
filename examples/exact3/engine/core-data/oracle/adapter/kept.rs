
fn cd_encode_image(image:&KeptImage)->Vec<u8> {
    let mut dst=vec![0;KEPT_IMAGE_BYTES];
    let account=image.account_key.as_deref().unwrap_or_default();
    let mut pos=crate::k::cd_kept_begin(account.as_bytes(),&mut dst).unwrap();
    if pos==0 { return Vec::new(); }
    let count_at=pos-2;
    for (name,entry) in &image.entries {
        pos=crate::k::cd_kept_append(&mut dst,pos,count_at,name.as_bytes(),&entry.key,
            entry.etag.as_deref().unwrap_or_default().as_bytes(),
            entry.last_modified.as_deref().unwrap_or_default().as_bytes(),
            &entry.value.to_bytes()).unwrap();
        assert!(pos>0);
    }
    dst.truncate(pos as usize);
    dst
}

fn cd_decode_image(plan:&Plan, bytes:&[u8], account:Option<&str>)->Option<KeptImage> {
    let (types,fields,mut names)=crate::cd_tables(plan);
    let mut resources=vec![];
    for (i,row) in plan.resources.iter().enumerate() {
        let flags=u32::from(row.keep) | (u32::from(row.transient)<<1)
            | (u32::from(plan.fetch_named(plan.str(row.source)).is_some())<<2)
            | (u32::from(fetch_uses_secret(plan,i))<<3);
        resources.extend([names.len().try_into().ok()?,row.ty.0,flags,row.each.len]);
        crate::cd_text(&mut names,plan.str(row.name));
    }
    // Input is bounded by the K decoder. Every complete row includes a 32-byte key.
    let mut rows=vec![0;5*(bytes.len().min(KEPT_IMAGE_BYTES)/32)];
    let n=crate::k::cd_decode_for_account(bytes,account.unwrap_or_default().as_bytes(),
        account.is_some(),&types,&fields,&resources,&names,&mut rows).unwrap();
    if n==u32::MAX {return None;}
    let text=|offset:u32| {
        let at=offset as usize;
        let len=u16::from_le_bytes(bytes[at..at+2].try_into().unwrap()) as usize;
        core::str::from_utf8(&bytes[at+2..at+2+len]).unwrap()
    };
    let validator=|offset:u32| (offset!=u32::MAX).then(||text(offset)).and_then(valid_validator);
    let entries=rows[..n as usize*5].chunks_exact(5).map(|row|{
        let k=row[1] as usize;
        let v=row[4] as usize;
        let size=u32::from_le_bytes(bytes[v..v+4].try_into().unwrap()) as usize;
        (text(row[0]).to_owned(),KeptEntry{
            key:bytes[k..k+32].try_into().unwrap(),
            value:Value::from_bytes(&bytes[v+4..v+4+size]).unwrap(),
            etag:validator(row[2]),last_modified:validator(row[3]),
        })
    }).collect();
    Some(KeptImage{entries,account_key:account.map(ToOwned::to_owned)})
}

fn cd_validators(headers:&[(String,String)]) -> (Option<String>,Option<String>) {
    let mut values=String::new();
    let mut offsets=[0;2];
    for (name,value) in headers {
        assert!(crate::k::cd_extract_validators(name.as_bytes(),value.as_bytes(),
            &mut offsets,values.len().try_into().unwrap()).unwrap());
        values.push_str(value);
    }
    let [etag,modified]=offsets.map(|range|(range!=0).then(||
        values[(range>>32) as usize..(range as u32) as usize].to_owned()));
    (etag,modified)
}

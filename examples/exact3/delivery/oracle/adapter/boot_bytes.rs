pub(crate) fn encode_boot(b:&BootRecord)->Result<([u8;1024],usize)>{
    let mut v=[0;30];
    v[..11].copy_from_slice(&[b.root_floor,b.targets_floor,b.bootstrap_time_floor,b.quarantine,
        b.last_boot_id,b.abnormal as u64,b.stable as u64,b.installed_stage,b.activation,
        b.failed_recovery.is_some() as u64,b.failed_recovery.map_or(0,|id|id.0)]);
    let mut d=[0;192];
    d[..32].copy_from_slice(&b.owner);
    d[32..64].copy_from_slice(&b.binary);
    if let Some(p)=&b.pending{
        let [tag,armed,crashed,pixel,..]=pack_attempt(p);
        v[11..16].copy_from_slice(&[if tag==0{3}else{tag},p.id.0,armed,crashed,pixel]);
    }
    for (r,at,start) in [(b.active,16,64),(b.healthy,23,128)]{
        if let Some(r)=r{
            v[at..at+7].copy_from_slice(&[1,r.id.sequence,r.schema.min_read as u64,
                r.schema.max_read as u64,r.schema.writes as u64,r.envelope_bytes,r.manifest_bytes]);
            d[start..start+32].copy_from_slice(&r.id.manifest_sha256);
            d[start+32..start+64].copy_from_slice(&r.envelope_sha256);
        }
    }
    let mut data=[0;1024];
    let len=delivery_k::boot_bytes::del_encode_boot(&v,&d,&mut data).unwrap() as usize;
    if len==0{return Err(Error::LaunchRecord);}
    Ok((data,len))
}

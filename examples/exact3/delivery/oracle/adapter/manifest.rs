fn check_envelope(m:&BundleManifest,e:&BinaryEnvelope)->Result<()> {
    let packet=project(m,e);
    let mut detail=[0];
    let status=delivery_k::manifest::del_envelope(&packet,m.runtime_abi,e.runtime_abi,
        m.plan_format,e.plan_format,m.schema.min_read,m.schema.max_read,m.schema.writes,
        e.min_schema_version,e.plan_format_contract.is_some(),m.plan_requirements.is_some(),&mut detail).unwrap();
    let text=match status {
        0=>return Ok(()),
        1=>format!("manifest target {:?}",m.target),
        2=>format!("runtime ABI {}",m.runtime_abi),
        3=>format!("plan format {}",m.plan_format),
        4=>format!("grant {}",packet::get(&packet,detail[0])),
        5=>format!("capability {}",packet::get(&packet,detail[0])),
        6=>return Err(Error::Schema("manifest must read its written version within the binary schema floor")),
        7=>"missing Format-7 plan_requirements for contract-checked binary".into(),
        8=>return check_plan_format_contract(e.plan_format_contract.as_ref().unwrap(),
            m.plan_requirements.as_ref().unwrap()).map_err(Error::Envelope),
        _=>unreachable!(),
    };
    Err(Error::Envelope(text))
}

pub(crate) struct Index(Vec<Blob>);
impl Index {
    pub fn into_keys(self)->impl Iterator<Item=BlobDigest>{
        self.0.into_iter().map(|b|b.sha256)
    }
    pub fn into_values(self)->impl Iterator<Item=Blob>{self.0.into_iter()}
}
impl IntoIterator for Index{
    type Item=(BlobDigest,Blob);
    type IntoIter=std::iter::Map<std::vec::IntoIter<Blob>,fn(Blob)->(BlobDigest,Blob)>;
    fn into_iter(self)->Self::IntoIter{self.0.into_iter().map(|b|(b.sha256,b))}
}
pub(crate) fn blob_index<'a>(assets:impl IntoIterator<Item=(&'a str,Blob)>)->Result<Index>{
    let mut order=Vec::new();
    let mut sizes=Vec::new();
    let mut hashes=Vec::new();
    let mut count=0;
    for (name,blob) in assets {
        check_asset_path(name)?;
        hashes.extend(blob.sha256);
        sizes.push(blob.bytes);
        order.push(0);
        match delivery_k::manifest::del_insert(&hashes,&sizes,&mut order,count).unwrap(){
            0=>count+=1,1=>{},2=>return Err(Error::ConflictingBlobLength),
            _=>unreachable!(),
        }
    }
    Ok(Index(order[..count as usize].iter().map(|&i|{
        let i=i as usize;
        Blob{sha256:hashes[i*32..(i+1)*32].try_into().unwrap(),bytes:sizes[i]}
    }).collect()))
}

pub(crate) fn prepare_release(root:&Path,manifest:&BundleManifest,signed_manifest:&[u8],envelope:&[u8])->Result<Transfer>{
    let mut j=[0;3];
    let mut temp=None;
    let mut directory=None;
    let mut file=None;
    let mut index:Vec<(BlobDigest,Blob)>=vec![];
    let mut op=0;
    let mut error=None;
    loop {
        op=delivery_k::files::del_prepare(&mut j,op,error.is_some(),crate::packet::count32(index.len())?).unwrap();
        match op {
            9=>return Ok(temp.unwrap()),
            10=>return Err(error.unwrap()),
            _=>{}
        }
        let cursor=j[1] as usize;
        error=(||->Result<()>{
            match op{
                1=>temp=Some(Transfer::new(root)?),
                2=>directory=Some(temp.as_ref().unwrap().dir.ensure("release")?),
                3=>{
                    let name=match cursor{
                        0=>PIN.into(),1=>"manifest.json".into(),2=>"envelope.json".into(),
                        n=>hex(index[n-3].0),
                    };
                    file=Some(directory.as_ref().unwrap().create_file(&name)?);
                },
                4=>{
                    let f=file.as_mut().unwrap();
                    match cursor{
                        0=>f.write_all(&(signed_manifest.len() as u64).to_le_bytes())?,
                        1=>f.write_all(signed_manifest)?,
                        2=>f.write_all(envelope)?,
                        n=>f.write_all(&index[n-3].1.bytes.to_le_bytes())?,
                    }
                },
                5=>file.as_ref().unwrap().sync_all()?,
                6=>drop(file.take()),
                7=>index=blob_index(manifest.assets.entries())?.into_iter().collect(),
                8=>directory.as_ref().unwrap().sync()?,
                _=>unreachable!()
            }
            Ok(())
        })().err();
    }
}

fn perform(kind:u32,mut one:impl FnMut(u32)->Result<()>)->Result<()>{
    let mut op=0;
    let mut error=None;
    loop {
        op=delivery_k::files::del_effect(kind,op,error.is_some()).unwrap();
        match op{
            10=>return Ok(()),
            11=>return Err(error.unwrap()),
            _=>error=one(op).err(),
        }
    }
}

pub(crate) fn write_new(dir:&Directory,name:&str,bytes:&[u8])->Result<()>{
    let mut file=None;
    perform(0,|op|{
        match op{
            1=>file=Some(dir.create_file(name)?),
            2=>file.as_mut().unwrap().write_all(bytes)?,
            3=>file.as_ref().unwrap().sync_all()?,
            _=>unreachable!(),
        }
        Ok(())
    })
}

pub(crate) fn prepare_blob(root:&Path,blob:Blob,input:impl Read)->Result<Transfer>{
    let mut temp=None;
    let mut file=None;
    let mut input=Some(input);
    perform(1,|op|{
        match op{
            1=>temp=Some(Transfer::new(root)?),
            2=>file=Some(temp.as_ref().unwrap().dir.create_file("blob")?),
            3=>transfer_blob(input.take().unwrap(),blob,file.as_mut().unwrap())?,
            4=>file.as_ref().unwrap().sync_all()?,
            _=>unreachable!(),
        }
        Ok(())
    })?;
    Ok(temp.unwrap())
}

pub(crate) fn publish_blob(root:&Path,blob:Blob,temp:&Transfer)->Result<()>{
    let mut parent=None;
    let mut blobs=None;
    perform(2,|op|{
        match op{
            1=>parent=Some(Directory::open(root)?),
            2=>blobs=Some(parent.as_ref().unwrap().ensure("blobs")?),
            3=>temp.dir.rename("blob",blobs.as_ref().unwrap(),hex(blob.sha256))?,
            4=>blobs.as_ref().unwrap().sync()?,
            5=>parent.as_ref().unwrap().sync()?,
            _=>unreachable!(),
        }
        Ok(())
    })
}

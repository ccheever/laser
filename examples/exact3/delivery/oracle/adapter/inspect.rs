    fn inspect_blobs(&self,manifest:&BundleManifest)->Result<Vec<Blob>>{
        let mut job=[0;3];
        let mut index=Vec::<delivery_k::handoff::DelBlob>::new();
        let mut file=None;
        let mut op=0;
        let mut status=0;
        let mut error=None;
        loop{
            op=delivery_k::handoff::del_inspect(&mut job,&mut index,op,status).unwrap();
            match op{
                5=>return Ok(index[..job[2] as usize].iter().copied().map(Blob::from).collect()),6=>return Err(error.unwrap()),_=>{}
            }
            let cursor=job[1] as usize;
            let response=(||->Result<u32>{
                match op{
                    1=>index=blob_index(manifest.assets.entries())?.into_values().map(Into::into).collect(),
                    2=>{
                        file=open_blob(&self.root,Blob::from(index[cursor]).sha256)?;
                        return Ok(file.is_none() as u32)
                    },
                    3=>match verify_blob(file.take().unwrap(),Blob::from(index[cursor])){
                        Ok(())=>{},
                        Err(Error::BlobDigest|Error::BlobLength)=>return Ok(1),
                        Err(e)=>return Err(e)
                    },
                    _=>unreachable!()
                }
                Ok(0)
            })();
            status=response.unwrap_or_else(|e|{error=Some(e);2});
        }
    }

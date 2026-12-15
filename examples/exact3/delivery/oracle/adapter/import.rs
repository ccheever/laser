    pub fn import_embedded_blob(&mut self,digest:BlobDigest,input:impl Read)->Result<()> {
        let mut entries=Some(self.embedded_assets.entries());
        let mut stream=Some(input);
        let mut selected=None;
        let mut temp=None;
        let mut _lock=None;
        let mut op=0;
        let mut error=None;
        let mut found=false;
        let mut matched=false;
        loop {
            op=delivery_k::handoff::del_import(op,error.is_some(),found,matched).unwrap();
            match op{
                6=>return Ok(()),7=>return Err(Error::UnexpectedBlob),8=>return Err(error.unwrap()),_=>{}
            }
            error=(||->Result<()>{
                match op{
                    1=>{
                        selected=entries.as_mut().unwrap().next().map(|(_,b)|b);
                        found=selected.is_some();
                        matched=selected.is_some_and(|b|b.sha256==digest);
                    },
                    2=>{
                        drop(entries.take());
                        temp=Some(prepare_blob(&self.root,selected.unwrap(),stream.take().unwrap())?);
                    },
                    3=>found=self.blob_present(selected.unwrap())?,
                    4=>_lock=Some(self.transaction()?),
                    5=>publish_blob(&self.root,selected.unwrap(),temp.as_ref().unwrap())?,
                    _=>unreachable!()
                }
                Ok(())
            })().err();
        }
    }

    fn reuse(&mut self,embedded:&Generation,blob:Blob)->bool {
        let assets=self.embedded_assets.clone();
        let mut entries=Some(assets.entries());
        let mut name=None;
        let mut asset=None;
        let mut op=0;
        let mut found=false;
        let mut matched=false;
        loop {
            op=delivery_k::handoff::del_reuse(op,found,matched).unwrap();
            match op{
                1=>{
                    let entry=entries.as_mut().unwrap().next();
                    name=entry.map(|(name,_)|name);
                    found=entry.is_some();
                    matched=entry.is_some_and(|(_,b)|b==blob);
                },
                2=>{
                    let path=name.unwrap().to_owned();
                    asset=embedded.open_asset(&path).ok();
                    drop(entries.take());
                    found=asset.is_some();
                },
                3=>found=self.import_embedded_blob(blob.sha256,asset.take().unwrap()).is_ok(),
                4=>return false,
                5=>return true,
                _=>unreachable!()
            }
        }
    }


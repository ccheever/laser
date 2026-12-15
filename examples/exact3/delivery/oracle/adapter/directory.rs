    pub fn clear(&self) -> Result<()> {
        let mut frame=[0;3];
        let (mut op,mut status)=(0,0);
        let mut names=Vec::new();
        let mut child=None;
        let mut error=None;
        loop {
            op=delivery_k::collection::del_clear(&mut frame,op,status,names.len().try_into().unwrap()).unwrap();
            let index=frame[1] as usize;
            if op==10 {return Ok(());}
            if op==11 {return Err(error.unwrap());}
            let result=(||->Result<u32>{
                match op {
                    1=>names=self.names()?,
                    2=>match self.child(&names[index]){
                        Ok(None)=>return Ok(1),
                        Ok(entry)=>child=entry,
                        Err(Error::Io(e)) if is_leaf(&e)=>return Ok(2),
                        Err(e)=>return Err(e),
                    },
                    3=>child.as_ref().unwrap().clear()?,
                    4=>self.remove_empty(&names[index])?,
                    5=>self.unlink_file(&names[index])?,
                    6=>drop(child.take()),
                    _=>unreachable!(),
                }
                Ok(0)
            })();
            status=result.unwrap_or_else(|e|{error=Some(e);3});
        }
    }

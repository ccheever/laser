    let mut ancestors=path.ancestors().skip(1).take_while(|p|p.has_root());
    let mut current=None;
    let mut opened=None;
    let mut exists=false;
    let mut step=0;
    loop {
        let absent=matches!(&opened,Some(Err(e)) if io::Error::kind(e)==io::ErrorKind::NotFound);
        step=crate::k::sec_missing(step,absent,exists).unwrap();
        match step {
            1=>{
                let ancestor=ancestors.next().ok_or_else(missing_parent)?;
                current=Some(ancestor);
                opened=Some(open_parent(ancestor));
            }
            2=>exists=check_entry(current.unwrap(),true)?,
            3=>confirm_ancestry(current.unwrap(),&opened.take().unwrap()?,sync)?,
            4=>exists=check_entry(path,true)?,
            5=>return Ok(()),
            6=>return Err(directory::moved()),
            _=>return Err(opened.unwrap().err().unwrap())
        }
    }

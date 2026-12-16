    pub(super) fn source_at(&self,opened:&[u8],cursor:usize)->Result<Vec<u8>,String>{
        let mut image=vec![0;opened.len()*3];
        let n=k::ses_style_open(opened,&mut image).unwrap();
        image.truncate(n.try_into().unwrap());
        let mut text=String::from_utf8(image).unwrap();
        let tags=self.between[..cursor].iter().map(|(_,record)|u8::from(matches!(record,Between::Call{op:Op::SetStyle{..},..}))).collect::<Vec<_>>();
        let mut start=0;
        loop{
            start=k::ses_style_next(&tags,cursor.try_into().unwrap(),start).unwrap();
            if start==0 {return Ok(text.into_bytes())}
            let Between::Call{op:Op::SetStyle{test_id,property,value},source,..}=&self.between[start as usize-1].1 else{unreachable!()};
            text=match source{
                Some(SourceEdit::Argument(place,replacement))=>{
                    let mut bytes=vec![0;text.len()+replacement.len()];
                    let n=k::ses_style_replay(text.as_bytes(),place.was.as_bytes(),replacement.as_bytes(),place.start as u64,place.end as u64,&mut bytes).unwrap();
                    if n<0{return Err("The recorded component argument changed before replay. Reopen on the recorded source.".into())}
                    bytes.truncate(n as usize);
                    String::from_utf8(bytes).unwrap()
                }
                _=>{
                    let result=match source{
                        Some(SourceEdit::Declaration(place))=>crate::edit::replay_at(&text,place,test_id,property,value),
                        None=>crate::edit::apply(&text,test_id,property,value).map(|(after,_)|after),
                        _=>unreachable!()
                    };
                    result.map_err(|r|format!("a typed edit replays refused: {}",r.message()))?
                }
            };
        }
    }

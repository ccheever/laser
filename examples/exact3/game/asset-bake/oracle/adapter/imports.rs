        let kind=assets.get(target).map_or(0,|a|a.0 as u32);
        if kind==0 {
            let op=ab_bridge::ab_import_action(kind,0,b"").unwrap();
            let (fault,line)=bake_issue(op,kind,0,0,0,target,"","");
            refused.push(fault.nearest(near(target,&mut assets.keys().copied())).at(at(p),line));
            continue;
        }
        let mut s=match text(p,b).map(|t|settings::settings(&t)){
            Err(r)=>{refused.push(r);continue;}
            Ok(Err(f))=>{faults_at(p,f,&mut refused);continue;}
            Ok(Ok(s))=>s,
        };
        let flags=[s.pack_pcm.is_some(),s.aseprite.is_some(),s.grid.is_some(),!s.rects.is_empty(),
            s.filter.is_some(),s.whole.is_some()].iter().enumerate().fold(0,|v,(i,b)|v|((*b as u32)<<i));
        let group=s.group.as_deref().unwrap_or("start");
        match ab_bridge::ab_import_action(kind,flags,group.as_bytes()).unwrap(){
            16=>{
                let (path,group)=s.aseprite.as_ref().unwrap();
                let loaded=file(path).ok_or_else(||"missing JSON export".to_string())
                    .and_then(|bytes|crate::aseprite::read(bytes,assets[target].1,seeds));
                match loaded{
                    Ok(mut sheet)=>{
                        s.rects=std::mem::take(&mut sheet.rects);
                        sheets.insert(target,(path.clone(),group.clone(),sheet));
                    }
                    Err(why)=>refused.push(crate::aseprite::fault(why).at(at(path),0)),
                }
            }
            17=>{}
            op=>{
                let (fault,line)=bake_issue(op,kind,s.pack_pcm.unwrap_or(0),0,0,target,"","");
                refused.push(fault.at(at(p),line));
                continue;
            }
        }
        set.insert(target,(s,p.clone()));
    }

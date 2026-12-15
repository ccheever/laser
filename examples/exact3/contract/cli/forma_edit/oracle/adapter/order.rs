    let mut places=Vec::new();
    let mut hashes=Vec::new();
    for r in rows {
        places.extend([r.line,r.col,hashes.len().try_into().unwrap(),r.sha256.len().try_into().unwrap()]);
        hashes.extend(r.sha256.bytes());
    }
    let mut ids=vec![0;rows.len()];
    let code=crate::fe::cli_splice(text.as_bytes(),&hashes,&places,&mut ids).unwrap();
    if code<0 {
        let r=rows[ids[0] as usize];
        let message=match code{
            -4=>format!("the file changed since line {} was selected: select it again once it has reloaded",r.line),
            -5=>format!("two set-rows name the attribute at line {}, column {}: send one",r.line,r.col),
            _=>panic!("bad K splice {code}"),
        };
        return Err(Refusal::at(message,r.line,r.col))
    }
    let order=ids.into_iter().map(|i|rows[i as usize]);

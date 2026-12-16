#[allow(dead_code,unused_imports)]
mod patch_api {include!("abi/patch.rs");}

fn check_patch(r:&Rows,original:&runs::RunPatch,raw:&[(usize,usize,usize)],changes:&[(usize,Keyed)],
               facts:&[usize],want:&[usize],visits:u64,edits:&[usize],new:&[&str]){
    let words=|v:&[usize]|v.iter().map(|&x|x as u64).collect::<Vec<_>>();
    let n=raw.len()+changes.len();
    let mut sorted=vec![0;3*n];
    let mut added=vec![0;facts.len()];
    let mut gaps=vec![0;2*(n+1)];
    let mut flags=vec![0;n];
    let mut counts=[0;4];
    let old_len=r.kept.len() as u64;
    let length=new.len() as u64;
    let mut keyed_words=words(facts);
    for x in keyed_words.iter_mut().skip(1).step_by(2){ if *x==u64::from(u32::MAX){*x=u64::MAX;} }
    assert_eq!(native::cp_rows_structure_runs(old_len,length,&words(&packed(raw)),&keyed_words,&mut sorted,
        &mut vec![0;3*n],&mut added,&mut gaps,&mut flags,&mut counts).unwrap(),0);
    sorted.truncate(3*counts[0] as usize);
    flags.truncate(counts[0] as usize);
    added.truncate(2*counts[1] as usize);
    gaps.truncate(2*counts[2] as usize);
    assert_eq!(sorted,words(&packed(&original.runs)));
    assert_eq!(added,words(want));
    assert_eq!(counts[3] as u64,visits);
    let mut cursor=[0;5];
    let mut actual=vec![];
    loop{
        let op=native::cp_rows_edit(&sorted,&gaps,&flags,length,counts[1],&mut cursor).unwrap();
        match op{
            0=>break,
            1=>actual.extend([1,cursor[2],0,0]),
            2=>actual.extend([2,cursor[2],cursor[3],cursor[4]]),
            _=>panic!()
        }
        assert!(actual.len()<=edits.len());
    }
    assert_eq!(actual,words(edits));
    let mut store=patch_api::host::Session::new(1).unwrap();
    store.create(0).unwrap();
    let mut ends=Vec::new();
    let mut text=Vec::new();
    for a in added.chunks_exact(2){
        text.extend_from_slice(changes[a[1] as usize].1.identity.as_bytes());
        ends.extend([a[0],text.len() as u64]);
    }
    assert!(store.seal(0,length,&sorted,&ends,&text).unwrap());
    assert_eq!(store.measure(0,0).unwrap(),length);
    let mut words=|field|vec![0;store.measure(0,field).unwrap() as usize];
    let mut output=words(1);
    let mut names=words(2);
    let mut bytes=vec![0;store.measure(0,3).unwrap() as usize];
    assert!(store.view(0,&mut output,&mut names,&mut bytes).unwrap());
    assert_eq!((&output,&names,&bytes),(&sorted,&ends,&text));
    for i in 0..=old_len{
        assert_eq!(store.position(0,i).unwrap(),original.map_old(i as usize).map_or(0,|p|p as u64+1));
    }
    for id in new.iter().copied().chain(r.kept.iter().map(|k|k.identity.as_str())).chain(["missing"]){
        let old=r.at.get(id).map_or(u64::MAX,|&i|i as u64);
        assert_eq!(store.lookup(0,id.as_bytes(),old).unwrap(),original.index_of(id,&r.at).map_or(0,|p|p as u64+1));
    }
    let indices:Vec<_>=names.iter().step_by(2).copied().collect();
    let mut selected=vec![0;length as usize];
    assert_eq!(native::cp_rows_identities(&output,&indices,old_len,&mut selected).unwrap(),0);
    let names:Vec<_>=selected.iter().map(|&i|if i<old_len{r.kept[i as usize].identity.as_str()}else{
        original.inserted[(i-old_len) as usize].1.as_str()
    }).collect();
    assert_eq!(names,original.identities(&r.kept));
    assert_eq!(names,new);
    store.destroy(0).unwrap();
}

fn check_recurring(){
    let mut r=rows(&["k"],1);
    for mode in 0..64{
        r.width=if mode&1==0 {None}else{Some(1)};
        r.duplicates=mode&2!=0;
        r.positions=mode&4!=0;
        let appending=mode&8!=0;
        let owns=mode&16!=0;
        let same=mode&32!=0;
        r.kept[0].own=owns;
        r.kept[0].item=Value::Unit;
        let k=Recurring(&r,Default::default());
        let query=|op,present|native::cp_rows_recurring(op,present,same,owns,r.width==Some(1),r.duplicates,r.positions,appending).unwrap();
        assert_eq!(query(3,false),u32::from(k.unique_len(appending).is_some()));
        for idx in 0..2{
            let key=if same{"k"}else{"different"};
            assert_eq!(query(0,idx==0),u32::from(k.identity(idx,&Value::str(key)).is_some()));
            assert_eq!(query(4,idx==0),u32::from(k.identity_index(if idx==0{"k"}else{"missing"}).is_some()));
            let value=if same{Value::Unit}else{Value::Bool(true)};
            let result=k.stands(idx,&value);
            assert_eq!(query(1,idx==0),u32::from(result.is_some())+2*k.1.take() as u32);
        }
        assert_eq!(k.at(0),"k");
        assert_eq!(query(2,true),1+2*k.1.take() as u32);
    }
    let mut values=vec![Value::Unit,Value::Bool(true),Value::Bool(false),Value::NONE,Value::str(""),Value::str("a long string of 18"),Value::str("é")];
    for x in [0_u64,1,1<<63,0x7ff0000000000000,0xfff0000000000000,0x7ff8000000000001,0x7ff8000000000002]{
        let v=Value::Number(f64::from_bits(x));
        values.push(v.clone());
        values.push(Value::some(Value::list(vec![Value::record(vec![Value::Unit,v])])));
    }
    for a in &values{
        r.kept[0].key=a.clone();
        let k=Recurring(&r,Default::default());
        for b in &values{
            assert_eq!(native::cp_rows_key_equal(&key_wire(a),&key_wire(b)).unwrap(),k.identity(0,b).is_some());
        }
    }
}

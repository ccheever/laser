fn cli(words:Vec<String>){
    let mut v=vec![words.len()as u8];
    for w in &words{v.push(w.len()as u8);v.extend(w.as_bytes())}
    match arguments(&words){
        Ok((_,label,mode))=>{
            let (kind,edit,w,p,n)=match mode{Mode::Read=>(1,0,0,0,0),Mode::Sync=>(2,4,0,0,0),Mode::Pace(e,s)=>(0,e as u64,s.width as u64,s.period.as_millis()as u64,s.count as u64)};
            v.push(0);
            for i in [label.backend as u64,label.shape as u64,label.layout as u64,label.session as u64,label.rows as u64,kind,edit,w,p,n]{v.extend(i.to_be_bytes())}
        },
        Err(e)=>v.push(match e.as_str(){
            "choose a directory, mode, backend, shape, layout, session and row count"=>1,
            "use layout inline or apart"=>2,"use native or sqlite"=>3,"use shape small, large or mixed"=>4,
            "SESSION must be a nonnegative integer"=>5,"use 3000 or 24000 rows"=>6,
            "use pace, read or sync with the listed arguments"=>7,"use edit field, body, resize or same"=>8,
            "use width 100, or 1 or 10 for field"=>9,"use interval 0, 200, 100 or 50 ms"=>10,
            "REPLIES must be from 1 to 300"=>11,_=>panic!("{e}")})
    }
    crate::vector("cli",&v)
}
pub(super) fn trials(){
    let base=[".","pace","native","mixed","apart","1","24000","field","100","50"].map(str::to_owned).to_vec();
    for n in 0..=10{cli(base[..n].to_vec())}
    for b in ["read","sync","x"]{let mut a=base[..7].to_vec();a[1]=b.into();cli(a)}
    for (index,s) in [(1,"read"),(1,"wrong"),(2,"sqlite"),(2,"x"),(3,"large"),(3,"small"),(3,"x"),(4,"inline"),(4,"x"),(5,""),(5,"-1"),(5,"+03"),(5,"18446744073709551615"),(5,"18446744073709551616"),(6,"3000"),(6,"3001"),(7,"same"),(7,"resize"),(7,"body"),(7,"x"),(8,"1"),(8,"10"),(8,"010"),(9,"0"),(9,"100"),(9,"200"),(9,"49")]{
        let mut a=base.clone();a[index]=s.into();
        cli(a.clone());
        if index==8{a[7]="body".into();cli(a)}
    }
    for s in ["0","1","+11","300","301","4294967296",""]{let mut a=base.clone();a.push(s.into());cli(a.clone());a.push("1".into());cli(a)}
    for rows in [1,10,37]{
        let mut history=History::new(Shape::Small,rows);
        let mut v=vec![rows as u8];
        for (i,edit) in [Edit::Field,Edit::Body,Edit::Resize,Edit::Same,Edit::Resize].into_iter().enumerate(){
            let b=history.input(edit,10,i,Durability::Strict);
            v.extend([edit as u8,b.seq as u8]);
            for d in b.deltas{
                let DeltaEdit::Put(row)=d.edit else{panic!()};
                let [exact_collection_api::Value::Text(id),exact_collection_api::Value::Unsigned(n),exact_collection_api::Value::Bytes(data)]=row.fields.as_slice() else{panic!()};
                v.extend([id.parse::<u8>().unwrap(),*n as u8,data.len()as u8,data[0]]);
            }
        }
        crate::vector("versions",&v)
    }
    for (shape,rows) in [(Shape::Small,3001),(Shape::Mixed,3017),(Shape::Large,2441)]{
        let mut v=vec![shape as u8];
        v.extend((rows as u32).to_be_bytes());
        let chunk=shape.chunk(false);
        /*fill*/
            v.extend((first as u32).to_be_bytes());
            v.extend((rows.min(first+chunk)as u32).to_be_bytes());
            v.push((mode==Durability::Strict)as u8);
        }
        crate::vector("fill",&v)
    }
    let mut i=0u32;
    /*age*/
        if [0,1,198,199,200,201,2199,2200,2201,2299].contains(&i){
            let mut v=i.to_be_bytes().to_vec();
            v.extend((index as u32).to_be_bytes());
            v.extend([width as u8,(mode==Durability::Strict)as u8]);
            crate::vector("age",&v)
        }
        i+=1;
    }}
}

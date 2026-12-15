#[test]
fn shapes_extra_bake(){
    let mut index=BTreeMap::<&str,()>::new();
    for key in ["ab","", "é","a","\0","aa","abcd","ab","é","ω","😀"] {
        for query in [key, "", "a", "aba", "ABC", "z", "é", "ê", "😀", "😀x"] {
            let mut fields=vec![query];
            fields.extend(index.keys().copied());
            let tag=if index.contains_key(query) { "H" } else { "I" };
            let at=index.keys().take_while(|&&k|k<query).count();
            crate::observe::record(63,&[],&fields,&format!("{tag}{at}"));
        }
        index.insert(key,());
    }
    struct Probe{live_only:bool,baked:bool}
    fn check(mut readers:BTreeMap<usize,Probe>,enabled:bool,pages:bool,events:&mut String)->Result<(),String>{
        let mut refusal=|site:usize,reason:&str,_:(),_:()|format!("{site}:{reason}");
        let (map,app)=((),());
        // BAKED
    }
    fn decision(in_each:bool,live:bool,pages:bool,reason:&str,slots:&[usize],writable:&[usize],fixed:&[usize])->String{
        let mutable=slots.iter().any(|i|writable.contains(i));
        // DEFER
    }
    for mask in 0..256u32{
        let live=mask&1!=0;
        let pages=mask&2!=0;
        let mut words=vec![live as u32,pages as u32];
        let mut readers=BTreeMap::new();
        for (k,id) in [1,17,21].into_iter().enumerate(){
            let tag=mask>>(2+k*2);
            let r=Probe{live_only:tag&1!=0,baked:tag&2!=0};
            words.extend([id as u32,r.live_only as u32,r.baked as u32]);
            readers.insert(id,r);
        }
        let mut events=String::new();
        if let Err(e)=check(readers,live,pages,&mut events){
            if events.is_empty(){events.push('E');}
            events.push_str(&e);
        }
        crate::observe::record(45,&words,&[],&events);
        if mask>=128{continue}
        let in_each=mask&4!=0;
        let slots=[0,1];
        let mut keys=vec![live as u32,pages as u32,in_each as u32];
        let (mut writable,mut fixed)=(vec![],vec![]);
        for i in slots{
            let w=(mask>>(3+2*i))&1;
            let f=(mask>>(4+2*i))&1;
            if w==1{writable.push(i);}
            if f==1{fixed.push(i);}
            keys.extend([w,f]);
        }
        for reason in ["text is not a row field path","text is not a row field patx","text is not a row field path?",""]{
            let result=decision(in_each,live&&!pages,pages,reason,&slots,&writable,&fixed);
            crate::observe::record(47,&keys,&[reason],&result);
        }
    }
    for n in 0..4{
        let mut rows=vec![];
        let mut fields=vec![];
        for (key,children) in [("1","[]"),("null","[{}]"),("\"α\"","[1,2]")].into_iter().take(n){
            fields.extend([key,children]);
            rows.push(format!("[{key},{children}]"));
        }
        crate::observe::record(46,&[0,0],&fields,&format!("[{}]",rows.join(",")));
    }
    for item in ["","i","items[2]"]{
        crate::observe::record(46,&[1,0],&[item],&format!("children:{item}[1]"));
    }
    for region in [0,1,99,1000]{
        crate::observe::record(46,&[2,region],&[],&format!("rowMarkdown{region}"));
    }
}

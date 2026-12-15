
#[test]
fn harvest_parts(){
    use std::io::Write;
    let mut f=std::fs::File::create(std::env::var("PARTS").unwrap()).unwrap();
    for (_,files,runs) in cases(){
        let mut v=alloc::vec![0,checked(&files,&runs,&pages(),&[],Checks::Sound) as u64];
        for (id,end,used) in files{v.extend([id as u64,end,used]);}
        for (id,p,n) in pages(){v.extend([id as u64,p,n]);}
        for part in runs.into_iter().flatten(){
            v.extend([part.file as u64,part.offset,part.length as u64,part.first[0].into(),part.last[0].into()]);
        }
        writeln!(f,"{v:?}").unwrap();
    }
    for (_,files,values) in value_cases(){
        let mut v=alloc::vec![1,values_checked(&files,&values) as u64];
        for (id,end,used) in files.into_iter().chain(values){v.extend([id as u64,end,used]);}
        writeln!(f,"{v:?}").unwrap();
    }
}

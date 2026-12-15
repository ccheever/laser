    let all=names.iter().map(|n|Name{..*n}).chain(files).collect::<Vec<_>>();
    let mut text=vec![];
    let mut spans=vec![];
    for n in &all{
        let start=text.len();
        text.extend(n.text.as_bytes());
        spans.extend([start as u32,text.len()as u32,n.code as u32+2*(n.kind==Kind::Rectangle)as u32]);
    }
    let mut prior=vec![0;all.len()];
    let mut hashes=vec![0;all.len()];
    let count=ab_bridge::ab_collisions(&text,&spans,seeds.has(Seed::CodeSoundsIgnored),seeds.has(Seed::IdsUnchecked),
        &mut hashes,&mut vec![0;all.len()],&mut vec![0;all.len()],&mut prior).unwrap();
    assert_ne!(count,u32::MAX);
    let place=|n:&Name|match n.file{""=>(at(n.text),0),f=>(f.to_string(),n.line)};
    for (i,&p) in prior.iter().enumerate(){
        if p==u32::MAX{continue;}
        let n=&all[i];
        let old=&all[p as usize];
        let (f,l)=place(old);
        let which=|code:bool|[""," (a sound made in code)"][code as usize];
        let message=format!("`{}`{} and `{}`{} ({f}:{l}) have one id, {:#018x}",n.text,which(n.code),old.text,which(old.code),hashes[i]);
        let (file,line)=place(n);
        refused.push(Fault::new("A-collision",message,"rename one of them").at(file,line));
    }

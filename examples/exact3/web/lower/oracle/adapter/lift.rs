fn lift(args:&[&Entry],literal:bool,leaf:impl Fn(&[&Entry])->Option<Entry>)->Entry {
    fn encode<'a>(e:&'a Entry,entries:&mut Vec<&'a Entry>,nodes:&mut Vec<u32>,spans:&mut Vec<u32>,keys:&mut String)->u32 {
        if let Some((c,y,n))=e.choice.as_deref() {
            let yes=encode(y,entries,nodes,spans,keys);
            let no=encode(n,entries,nodes,spans,keys);
            spans.extend([u32::try_from(keys.len()).unwrap(),c.key().len().try_into().unwrap()]);
            keys.push_str(c.key());
            nodes.extend([0,c.taken.map_or(0,|v|1+v as u32),yes,no]);
        } else {
            spans.extend([u32::MAX,0]);
            nodes.extend([0;4]);
        }
        entries.push(e);
        (entries.len()-1).try_into().unwrap()
    }
    if args.iter().any(|arg|arg.credential.exceeded()) {return beyond_limit(literal)}
    let (mut entries,mut nodes,mut spans,mut text)=(vec![],vec![],vec![],String::new());
    let roots:Vec<_>=args.iter().map(|e|encode(e,&mut entries,&mut nodes,&mut spans,&mut text)).collect();
    let (count,tape,events)=expansion(&mut nodes,&roots,&spans,&text);
    let mut values=vec![];
    let mut selected=tape.into_iter();
    for &event in &events[1..] {
        if event==0 {
            let input:Vec<_>=selected.by_ref().take(args.len()).map(|i|entries[i as usize]).collect();
            values.push(leaf(&input).unwrap_or_default());
        } else {
            let cond=&entries[(event-1) as usize].choice.as_deref().unwrap().0;
            let no=values.pop().unwrap();
            let yes=values.pop().unwrap();
            values.push(choice(Entry::default(),(cond.clone(),yes,no),true));
        }
    }
    if count==65 {return beyond_limit(literal)}
    let mut result=values.pop().unwrap();
    result.credential.literal=literal;
    result
}

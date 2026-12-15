pub(crate) fn matches(plan:&Plan,code:Code,scope:&Scope,test:fn(&str)->bool,prop:u32)->bool {
    fn encode(v:&Entry,rows:&mut Vec<u32>,spans:&mut Vec<u32>,text:&mut String)->u32 {
        let row=if let Some((c,y,n))=v.choice.as_deref() {
            let yes=encode(y,rows,spans,text);
            let no=encode(n,rows,spans,text);
            [1,c.taken.map_or(0,|b|1+b as u32),yes,no,0,0]
        } else {
            let first=spans.len()/2;
            for s in v.value.as_ref().and_then(Value::as_str).into_iter()
                .chain(v.fragments.iter().flat_map(|parts|parts.iter().map(String::as_str))) {
                spans.extend([u32::try_from(text.len()).unwrap(),s.len().try_into().unwrap()]);
                text.push_str(s);
            }
            [0,0,0,0,first.try_into().unwrap(),(spans.len()/2-first).try_into().unwrap()]
        };
        let root=(rows.len()/6).try_into().unwrap();
        rows.extend(row);
        root
    }
    let mut scope=scope.clone();
    scope.alternatives=true;
    scope.credential_alternatives=Some(test);
    lower_checked(plan,code,&scope,None,&mut false,None).is_ok_and(|value|{
        let mut rows=Vec::new();
        let mut spans=Vec::new();
        let mut text=String::new();
        let root=encode(&value,&mut rows,&mut spans,&mut text);
        let evidence=value.credential.leaves as u32 | ((value.credential.literal as u32)<<8);
        field_matches(&rows,root,evidence,prop,&spans,&text)
    })
}

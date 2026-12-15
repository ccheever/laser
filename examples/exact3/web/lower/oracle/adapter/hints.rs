pub(super) fn hint_values(entry:&Entry,hints:&mut BTreeSet<String>) {
    fn encode(entry:&Entry,rows:&mut Vec<u32>,text:&mut String)->u32 {
        if let Some((_,a,b))=entry.choice.as_deref() {
            let yes=encode(a,rows,text);
            let no=encode(b,rows,text);
            rows.extend([yes,no,0,0]);
        } else if let Some(s)=entry.value.as_ref().and_then(Value::as_str) {
            rows.extend([0,0,text.len().try_into().unwrap(),s.len().try_into().unwrap()]);
            text.push_str(s);
        } else {rows.extend([0,0,u32::MAX,0]);}
        (rows.len()/4).try_into().unwrap()
    }
    let mut rows=vec![];
    let mut text=String::new();
    let root=encode(entry,&mut rows,&mut text);
    hints.extend(hint_delta(&rows,root,&text));
}
fn scope_with(scope:&Scope,project:fn(u32)->u32)->Scope{
    let bits=project(scope.alternatives as u32 | ((scope.string_choices as u32)<<1)
        | ((scope.finite_items as u32)<<2) | ((scope.prove_id_text as u32)<<3));
    Scope {alternatives:bits&1!=0,string_choices:bits&2!=0,finite_items:bits&4!=0,
           prove_id_text:bits&8!=0,..scope.clone()}
}

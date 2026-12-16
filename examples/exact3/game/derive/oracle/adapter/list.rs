// Rust can see syntax and full path spellings before type resolution.
// Keep these interned keys private to one components! invocation.
let mut names=Vec::<String>::new();
let mut table=Vec::new();
let mut push=|section,ty:&Path| {
    let text=quote!(#ty).to_string();
    let path=names.iter().position(|p|gdr::gdr_path(p.as_bytes(),text.as_bytes()).unwrap())
        .unwrap_or_else(||{names.push(text);names.len()-1});
    table.push(gdr::GdrEntry{path:path as u32,section,short_id:0,named_id:0});
};
for (section,items) in [&sections.saved,&sections.engine_saved,&sections.derived,&sections.engine,&sections.looks].iter().enumerate(){
    for ty in items.iter(){push(section as u32,ty);}
}
for (ty,_,_) in &sections.tracks{push(5,ty);}
for ty in &sections.resources{push(6,ty);}
let mut plans=(0..table.len()).map(|i|gdr::gdr_component(&table,i as u32).unwrap());
let writer=|plan:&gdr::GdrComponent| if plan.engine!=0 {
    (quote!(ByEngine),quote!(Engine))
} else {
    (quote!(ByGame),quote!(Game))
};

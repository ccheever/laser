let prelude=if !urls.is_empty() || literal_build {crate::routes::prelude(plan,true,false)} else {String::new()};
let href=if !urls.is_empty() {crate::routes::href_helper(plan)?} else {String::new()};
let mut store=vec![];
let mut append=|rows:&mut Vec<u32>,id:u32,value:&str|{
    rows.extend([id,store.len().try_into().unwrap(),value.len().try_into().unwrap()]);
    store.extend_from_slice(value.as_bytes());
};
let mut links=vec![];
for (site,value) in urls {append(&mut links,site.0,&value);}
let mut slots=vec![];
for id in reached {
    let i=resource::slots(plan).binary_search(&id).map_err(|_|"region slot")?;
    let init=resource::sources::initial(plan,id,&mut Census::default());
    append(&mut slots,i.try_into().unwrap(),&init);
}
let mut texts=vec![];
for (site,code) in bindings {
    let value=crate::expr::lower(plan,code,&scope)
        .map_err(|why|format!("Cannot lower the text binding on node {} ({why})",site.0))?;
    append(&mut texts,site.0,&value);
}
let mut actions=vec![];
for (site,action) in handlers {
    let body=crate::expr::lower(plan,action.body,&scope)
        .map_err(|why|format!("Cannot lower action {} ({why})",plan.str(action.name)))?;
    append(&mut actions,site.0,&body);
}
let js=super::write_k(|dst|regions_k::web_regions_scalar(&store,&links,&slots,&texts,&actions,
    prelude.as_bytes(),href.as_bytes(),literal_build,resource::transactional(plan),presses,dst))?;

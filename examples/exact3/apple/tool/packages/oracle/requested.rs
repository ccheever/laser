use super::{assert_call,emit,ffi,field};
mod local { VIEW_TAG }
struct View { package:usize, tag:usize }
struct Plan { views:Vec<View>, strings:Vec<String> }
impl Plan {
    fn str(&self,i:usize)->&str {&self.strings[i]}
    fn push(&mut self,package:&str,tag:String){
        let n=self.strings.len();
        self.views.push(View{package:n,tag:n+1});
        self.strings.extend([package.into(),tag]);
    }
}
struct Decl { name:String }
struct Schema { views:Vec<Decl> }
fn reference(plan:&Plan,id:&str,schema:&Schema)->Result<(),String>{
CHECK_VIEWS
    Ok(())
}

pub(super) fn compare(index:usize,k:usize,stress:bool){
    let stem=["a","alpha-b","ninechars","abcdefghij","rust-view","é",""][k/13%7];
    let id=if k%17==0{stem.to_owned()}else{format!("local/{stem}")};
    let name=format!("Thing{}",k/23);
    let mut schema=Schema{views:vec![Decl{name:"Thing".into()},Decl{name:name.clone()}]};
    let tag=local::view_tag(&id,&name);
    let mut plan=Plan{views:vec![],strings:vec![]};
    plan.push("local/other","unrelated".into());
    if k%13!=0{
        let selected=match k%13 {
            1=>{schema.views.clear();tag},
            2=>format!("{tag}X"),
            3=>tag.replace("local-s","local-s0"),
            4=>tag.replace("local-s","local-x"),
            5=>tag.replacen('-',"_",1),
            6=>tag.replace("-Thing","_Thing"),
            7=>local::view_tag(&id,"Thing"),
            8=>local::view_tag(&id,""),
            9=>local::view_tag(&"z".repeat(stem.len()),&name),
            10=>String::new(),
            _=>tag,
        };
        plan.push(&id,selected);
        if k%3==0{plan.push(&id,"second".into());}
    }
    let answer=reference(&plan,&id,&schema).err().unwrap_or_default();
    let mut data=Vec::new();
    field(&mut data,&id);
    let mut names=Vec::new();
    for v in &schema.views{field(&mut names,&v.name);}
    field(&mut data,names);
    for v in &plan.views{
        field(&mut data,plan.str(v.package));
        field(&mut data,plan.str(v.tag));
    }
    if stress{assert_call(index,"requested",0,&data,answer.as_bytes(),ffi::at_packages_requested);}
    else{emit("requested",0,&data,answer.as_bytes());}
}

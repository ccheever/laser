use cl_ffi as k;
fn words(attrs:&[Attr])->Vec<u32>{
    attrs.iter().flat_map(|a|{
        let name=k::cl_col_attr(a.name.as_bytes()).unwrap();
        let value=string(a).map_or(0,|s|k::cl_col_string(s.as_bytes()).unwrap());
        let n=numeric_literal(&a.value);
        let kind=match a.value{
            Expr::Bool(true,_)=>1,Expr::Bool(false,_)=>2,Expr::Str(..)=>4,_ if n.is_some()=>3,_=>6
        };
        [name,value,kind,k::cl_col_points(kind,n.unwrap_or_default().to_bits()).unwrap()]
    }).collect()
}
fn is_virtual_list(tag:&str,attrs:&[Attr])->bool{
    k::cl_col_virtual(tag=="list",&words(attrs)).unwrap()
}
pub(super) fn row_list(attrs:&[Attr])->bool{k::cl_row_list(&words(attrs)).unwrap()}
fn literal<'a>(attrs:&'a[Attr],name:&str)->Option<&'a Attr>{attrs.iter().find(|a|a.name==name)}
fn string(a:&Attr)->Option<&str>{if let Expr::Str(s,_)=&a.value{Some(s)}else{None}}

pub(super) fn check_reveal(view:&[Node],args:&[Option<&Expr>])->Result<(),LowerError>{
    let [Some(Expr::Str(target,span)),_,_,_,_,row,_]=args else{return Ok(())};
    let needs=matches!(row,Some(Expr::Number(..)|Expr::Bool(..)|Expr::Template(..)|Expr::Str(..)));
    let mut stack:Vec<_>=view.iter().map(|n|(n,0)).collect();
    let mut nodes=vec![];
    while let Some((n,depth))=stack.pop(){
        let flags=match n{
            Node::Slot{..}|Node::Children{..}=>1,
            Node::Each{..}|Node::Use{..}=>2,
            Node::Element{tag,attrs,..}=>{
                let mut f=u32::from(is_virtual_list(tag,attrs))*4;
                if let Some(id)=literal(attrs,"id"){
                    f|=8;
                    if crate::routes::matches_id(&id.value,target)!=Some(false){f|=16}
                }
                f
            }
            _=>0,
        };
        nodes.extend([depth,flags]);
        for children in n.child_lists(){stack.extend(children.iter().map(|c|(c,depth+1)))}
    }
    if k::cl_check_reveal(&nodes,needs).unwrap()==0{return Ok(())}
    let location=if needs{" inside a row (or remove `row=`)"}else{""};
    err("type-scroll-into-view", format!("a keyed reveal needs a `list virtualized=true` with `id={target:?}`{location}. To reveal an element, use `scrollIntoView({target:?})` without a key"), *span)
}

fn key_kind(t:&Ty)->u32{
    match t {Ty::String|Ty::Enum(_)=>1,Ty::Number=>2,Ty::Bool=>3,Ty::Unknown=>4,_=>5}
}
fn list_kind(t:&Ty)->u32{
    match t{
        Ty::List(item)|Ty::BoundedList(item,_)=>match &**item{Ty::Option(t)=>key_kind(t),t=>key_kind(t)},
        _=>0
    }
}

fn message(code:u32,row:bool,name:&str,tag:&str,ty:&str,key:u32,keep:u32)->String{
    let mut dst=vec![0;512+name.len()+tag.len()+ty.len()];
    let n=k::cl_col_refusal(code,row,name.as_bytes(),tag.as_bytes(),ty.as_bytes(),key,keep,&mut dst).unwrap();
    assert_ne!(n,u32::MAX);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}

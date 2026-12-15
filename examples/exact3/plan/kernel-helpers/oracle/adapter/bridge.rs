use crate::{k,pack};
use exact_plan::{Plan,IconsRow};
use exact_kernel_style::Icon;

pub fn icon_of<'a>(plan:&'a Plan,row:&IconsRow)->Option<Icon<'a>>{
    let [_,sf,view,path,svg]=pack::icon_of(row);
    let string=|id:u32|plan.strings.get(id as usize).unwrap_or("");
    let path=string(path);
    let tag=k::kh_icon_of(path.as_bytes()).unwrap();
    (tag!=0).then(||Icon{sf:string(sf),view_box:string(view),path:&path[if tag==2{8}else{0}..],svg:string(svg),even_odd:tag==2})
}
pub fn icon_source(p:&Plan,id:PropId,v:PropValue)->PropValue{
    let Some(s)=v.as_str() else{return v};
    let data=pack::plan(p,&[]);
    let mut dst=vec![0;data.len()*4+s.len()+24];
    let n=k::kh_icon_source(&data,id as u32,s.as_bytes(),&mut dst).unwrap();
    PropValue::Str(crate::text(dst,n).into())
}
fn pins(p:&Plan,base:u32,data:&[u8],pairs:bool)->Option<u32>{
    let v=k::kh_window_with(&pack::plan(p,&[]),base,data,pairs,&mut vec![0;p.axes.len()*2]).unwrap();
    (v>>32!=0).then_some(v as u32)
}
pub fn window_with(p:&Plan,base:u32,pairs:&[(&str,&str)])->Option<u32>{
    let mut w=pack::Wire::default();
    for (name,value) in pairs{w.blob(name.as_bytes());w.blob(value.as_bytes());}
    pins(p,base,&w.0,true)
}
pub fn pinned(p:&Plan,text:&str,base:u32)->Option<u32>{pins(p,base,text.as_bytes(),false)}
pub fn tuples(p:&Plan)->u32{k::kh_tuples(&pack::plan(p,&[])).unwrap()}
pub fn tuple()->u32{TUPLE.with(|t|k::kh_tuple(&[t.get()]).unwrap())}
pub fn set_tuple(value:u32)->u32{
    TUPLE.with(|t|{
        let mut row=[t.get()];
        let old=k::kh_set_tuple(&mut row,value).unwrap();
        t.set(row[0]);
        old
    })
}

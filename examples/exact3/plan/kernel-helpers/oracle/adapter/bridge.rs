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
#[derive(Debug,Default,Clone)]
pub struct RuntimeFonts {
    rows:Vec<u32>,
    bytes:Vec<u8>,
    names:Vec<String>,
}
impl RuntimeFonts{
    pub fn intern(&mut self,name:&str,compiled:usize)->Option<u16>{
        let n=self.names.len();
        self.rows.resize(3+2*n,0);
        let old=self.bytes.len();
        self.bytes.resize(old+name.len(),0);
        let id=k::kh_intern(&mut self.rows,&mut self.bytes,name.as_bytes(),compiled as u64).unwrap();
        assert_ne!(id,u32::MAX-1);
        if self.rows[0] as usize>n{
            self.names.push(std::str::from_utf8(&self.bytes[old..]).unwrap().into());
        }else{self.bytes.truncate(old);}
        id.try_into().ok()
    }
    pub fn names(&self)->&[String]{&self.names}
    pub fn truncate(&mut self,n:usize){
        if self.rows.is_empty(){self.rows.push(0)}
        let used=k::kh_truncate(&mut self.rows,pack::word(n)).unwrap();
        assert_ne!(used,u32::MAX);
        self.bytes.truncate(used as usize);
        self.names.truncate(self.rows[0] as usize);
    }
    pub fn interned(&self)->Vec<(String,u16)>{
        let mut order=vec![0;self.names.len()];
        let rows=if self.rows.is_empty(){&[0][..]}else{&self.rows};
        k::kh_interned(rows,&self.bytes,&mut order).unwrap();
        order.iter().map(|&i|(self.names[i as usize].clone(),rows[2*i as usize+2] as u16)).collect()
    }
}
pub fn runtime_family_members(list:&str)->Vec<RuntimeFamilyMember>{
    let mut spans=[0;192];
    let len=k::kh_runtime_family_members(list.as_bytes(),&mut spans).unwrap();
    spans[..3*len as usize].chunks_exact(3).map(|v|RuntimeFamilyMember{name:list[v[0] as usize..v[1] as usize].into(),quoted:v[2]!=0}).collect()
}
pub fn plan_stack(p:&Plan,s:&str)->Option<u16>{
    k::kh_plan_stack(&pack::plan(p,&[]),s.as_bytes()).unwrap().try_into().ok()
}
pub fn names_font_token(p:&Plan,s:&str)->bool{
    k::kh_names_font_token(&pack::plan(p,&[]),s.as_bytes(),false).unwrap()
}
pub fn inherited_varying(p:&Plan,b:&exact_plan::BindingsRow,value:&Value,node:exact_plan::NodesId)->Result<(),BridgeError>{
    if let Some(t)=value.as_str(){
        if k::kh_inherited_varying(&pack::plan(p,&[]),t.as_bytes(),b.id.into(),b.kind as u32,node.0).unwrap(){
            return Err(BridgeError::StyleKind{style:StyleId::from_bit(b.id.into()).unwrap(),value:value.clone()})
        }
    }
    Ok(())
}
pub fn family_binding<'v>(p:&Plan,fonts:Option<&std::cell::RefCell<RuntimeFonts>>,b:&exact_plan::BindingsRow,value:&'v Value)->(&'v Value,Option<u16>){
    let mut w=pack::Wire::default();
    w.value(value);
    let r=k::kh_family_binding(&pack::plan(p,&[]),&w.0,b.id.into()).unwrap();
    let v=if r&1!=0 {let Value::Option(Some(inner))=value else{unreachable!()};inner.as_ref()}else{value};
    (v,if r&2!=0{fonts.and_then(|f| f.borrow_mut().intern(v.as_str().unwrap(),p.stacks.len()))}else{None})
}
pub fn prop_value(id:u16,value:&Value)->Result<(PropId,PropValue),BridgeError>{
    let mut w=pack::Wire::default();
    w.value(value);
    let mut dst=vec![0;64+w.0.len()*32];
    let result=k::kh_prop_value(id.into(),&w.0,&mut dst).unwrap();
    let n=result as u32;
    if result>>32==1{return Err(BridgeError::UnknownProp(id))}
    let prop=PropId::from_wire(id).unwrap();
    let out=match result>>32{
        2=>{
            let mut inner=value;
            for _ in 0..n/8{let Value::Option(Some(x))=inner else{unreachable!()};inner=x;}
            return Err(BridgeError::PropKind{prop,value:inner.clone()});
        }
        3=>return Err(BridgeError::Unset(prop)),
        4=>PropValue::Str(crate::text(dst,n).into()),
        5=>PropValue::Bool(n!=0),
        6=>PropValue::Int(i64::from_le_bytes(dst[..8].try_into().unwrap())),
        7=>PropValue::Float(f64::from_le_bytes(dst[..8].try_into().unwrap())),
        _=>panic!("insufficient prop buffer"),
    };
    Ok((prop,out))
}
use exact_kernel_style::style::{metrics,theme};
pub fn unsets(id:u16,value:&Value)->bool{
    value.as_str().is_some_and(|s|k::kh_unsets(id.into(),s.as_bytes(),metrics::text(s).unwrap_or(s).as_bytes()).unwrap())
}
pub fn set_style(patch:&mut StyleProps,id:u16,value:&Value,stacks:usize)->Result<StyleId,BridgeError>{
    let mut w=pack::Wire::default();
    w.value(value);
    let s=value.as_str().unwrap_or("");
    let mut payload=[0];
    let code=k::kh_set_style(id.into(),&w.0,metrics::text(s).unwrap_or(s).as_bytes(),stacks as u64,StyleProps::default().font_family.into(),theme::names(s.trim()),&mut payload).unwrap();
    if code==0{return Err(BridgeError::UnknownStyle(id))}
    let style=StyleId::from_bit(id.into()).unwrap();
    let mismatch=||BridgeError::StyleKind{style,value:value.clone()};
    let raw=payload[0];
    let v=match code{
        1=>return Err(mismatch()),
        2=>return Err(BridgeError::FontStack{index:raw as u32,stacks}),
        3=>StyleValue::Number(f64::from_bits(raw)),
        4=>StyleValue::Text(s.into()),
        5=>StyleValue::Auto,
        6=>StyleValue::Percent(f64::from_bits(raw)),
        7=>{patch.clear(exact_kernel_style::StyleMask::of(style));return Ok(style)}
        8=>StyleValue::Text(s[(raw>>32) as usize..raw as u32 as usize].into()),
        _=>unreachable!(),
    };
    patch.set_dynamic(style,&v).map_err(|e|if code==8{mismatch()}else{BridgeError::Style(e)})?;
    Ok(style)
}
fn plan_write(patch:&mut StyleProps,id:u16,v:&Value,p:&Plan,written:bool)->Result<StyleId,BridgeError>{
    let mut w=pack::Wire::default();w.value(v);
    let flags=k::kh_set_plan_style(&pack::plan(p,&[]),&w.0,id.into(),tuple(),pack::word(p.profiles.len()),written&&v.as_str().is_some_and(|s|metrics::named(s).is_some()),&mut vec![0;p.axes.len()*2]).unwrap();
    if flags==8{return Err(BridgeError::UnknownStyle(id))}
    if flags==9{return Err(BridgeError::StyleKind{style:StyleId::from_bit(id.into()).unwrap(),value:v.clone()})}
    let _scope=(flags&1!=0).then(||exact_kernel_style::style::profiled::declarations(p.profiles.iter().map(|r|(p.str(r.name),p.str(r.src),p.str(r.intent)))));
    let _theme=(flags&2!=0).then(||theme::bind(&theme_table(p)));
    let pin=Value::Number((flags>>32) as f64);
    set_style(patch,id,if flags&4!=0{&pin}else{v},p.stacks.len())
}
pub fn set_plan_style(patch:&mut StyleProps,id:u16,v:&Value,p:&Plan)->Result<StyleId,BridgeError>{
    plan_write(patch,id,v,p,false)
}
fn commit_written(patch:&mut StyleProps,b:&exact_plan::BindingsRow,id:StyleId){
    let mask=k::kh_written(if patch.written.has(id){u64::MAX}else{0},id as u32,b.written).unwrap();
    if mask&(1<<(id as u32%64))!=0{patch.written.set(id)}else{patch.written.clear(id)}
}
pub fn set_binding_style(patch:&mut StyleProps,b:&exact_plan::BindingsRow,v:&Value,p:&Plan)->Result<StyleId,BridgeError>{
    let id=plan_write(patch,b.id,v,p,b.written)?;
    commit_written(patch,b,id);
    Ok(id)
}
pub fn set_runtime_font_style(patch:&mut StyleProps,b:&exact_plan::BindingsRow,index:u16,stacks:usize)->Result<StyleId,BridgeError>{
    let id=set_style(patch,b.id,&Value::Number(index.into()),stacks)?;
    commit_written(patch,b,id);
    Ok(id)
}

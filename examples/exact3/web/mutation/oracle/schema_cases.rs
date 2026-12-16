// Exercise the original map, default normalization and inheritance branches
// with a small, closed projection. Real StyleProps also run in linked saves.
mod schema {
    use super::k;
    use crate::{exact_kernel_style,exact_plan};
    use std::cell::Cell;
    pub struct Binding {pub id:u16,pub kind:exact_plan::BindingKind}
    pub struct Facts {pub transition_css:Cell<bool>}
    pub struct Page {pub facts:Facts,pub bindings:Vec<Binding>}
    impl Page {fn view_bindings(&self)->impl Iterator<Item=&Binding>{self.bindings.iter()}}
    pub fn compare(n:u32)->Result<(),String>{
        let plan=Page{facts:Facts{transition_css:Cell::new(n&1!=0)},bindings:(0..14)
            .filter(|i|n&(2<<i)!=0).map(|id|Binding{id,kind:if n&32768==0 {exact_plan::BindingKind::Style}else{exact_plan::BindingKind::Other}}).collect()};
        exact_kernel_style::SEED.set(n);
        let mut js=String::new();
        include!("schema-reference.rs");
        let want=js;
        let mut js=String::new();
        include!("schema-adapter.rs");
        assert_eq!(js,want,"schema seed {n}");
        Ok(())
    }
}
mod exact_plan {
    #[derive(PartialEq)]
    pub enum BindingKind {Style,Other}
}
mod exact_kernel_style {
    use std::cell::Cell;
    thread_local!{pub static SEED:Cell<u32>=const {Cell::new(0)};}
    #[derive(Default)]
    pub struct StyleProps;
    impl StyleProps {pub fn get(&self,_:StyleId)->u32{SEED.get()}}
    #[derive(Copy,Clone)]
    pub enum StyleId {Transition,Animation,ClipPath,Filter,Rotate,BackdropFilter,LocalInsetTop,
        LocalInsetRight,LocalInsetBottom,LocalInsetLeft,BackgroundImage,Simple,Site,Absent}
    use StyleId::*;
    impl StyleId {
        pub const ALL:[Self;14]=[Transition,Animation,ClipPath,Filter,Rotate,BackdropFilter,
            LocalInsetTop,LocalInsetRight,LocalInsetBottom,LocalInsetLeft,BackgroundImage,Simple,Site,Absent];
        pub fn name(self)->&'static str{["t","a","c","f","r","b","it","ir","ib","il","bg","s","x","á"][self as usize]}
        pub fn inherited(self)->bool{SEED.get()&(1<<(self as u32+16))!=0}
    }
    pub mod row_json {
        pub fn row_json(id:super::StyleId,n:u32,value:&mut String) {
            let words=["null","true","-7","0.125","[1,2]","{\"z\":0,\"a\":1}","\"<\"","false"];
            value.push_str(words[((n as usize)>>((id as usize)%10))%words.len()]);
        }
    }
}
mod projection {
    use super::exact_kernel_style::StyleId::{self,*};
    pub const STYLES:[(StyleId,&str,());13]=[(Transition,"tr",()),(Animation,"a",()),(ClipPath,"cp",()),
        (Filter,"f",()),(Rotate,"r",()),(BackdropFilter,"bf",()),(LocalInsetTop,"t",()),
        (LocalInsetRight,"r",()),(LocalInsetBottom,"b",()),(LocalInsetLeft,"l",()),
        (BackgroundImage,"bg",()),(Simple,"-->",()),(Site,"site",())];
}
mod provenance {
    use super::exact_kernel_style::StyleId;
    pub fn site_css(s:StyleId)->bool{matches!(s,StyleId::Site)}
}

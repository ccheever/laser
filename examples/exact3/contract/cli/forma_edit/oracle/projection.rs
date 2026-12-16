mod contract_syntax {
    pub struct Span{pub line:u32}
    pub struct Param{pub name:String,pub span:Span}
    pub struct Params{pub list:Vec<Param>}
    pub struct Component{pub name:String,pub span:Span,pub params:Params}
    pub struct File{pub components:Vec<Component>}
}
use contract_syntax::*;
pub fn loan(names:&[u8],spans:&[u32])->File{
    let mut components:Vec<Component>=vec![];
    let mut at=0;
    for s in spans.chunks_exact(3){
        let span=Span{line:s[1]};
        let end=at+s[2] as usize;
        let name=std::str::from_utf8(&names[at..end]).unwrap().to_owned();
        at=end;
        if s[0]==0{components.push(Component{name,span,params:Params{list:vec![]}})}
        else{components.last_mut().unwrap().params.list.push(Param{name,span})}
    }
    assert_eq!(at,names.len());
    File{components}
}

// Supply literal component facts to the pinned source patterns.
#[test]
fn shapes_extra_authored(){
    enum Node {
        Element{tag:String,positional:Vec<bool>,children:Vec<Node>,span:u32},
        When{then:Vec<Node>,otherwise:Vec<Node>},
        Match{},
        Plain,
    }
    fn written_path(b:&bool)->Option<&'static str>{b.then_some("row")}
    fn element(node:&Node,file:bool,live_only:bool)->Result<bool,String>{
        let (node_span,node_file,var)=(1,true,"row");
        // ELEMENT
    }
    for kind in 0..4{
        for mask in 0..64u32 {
            let flag=|k|mask&(1u32<<k)!=0u32;
            let node=match kind {
                0=>Node::Element{tag:if flag(0){"text"}else{"view"}.into(),positional:vec![flag(1)],children:if flag(2){vec![Node::Plain]}else{vec![]},span:flag(3) as u32},
                1=>Node::When{then:vec![],otherwise:vec![]},
                2=>Node::Match{},
                _=>Node::Plain
            };
            let response=match element(&node,flag(4),flag(5)){Ok(true)=>"L".into(),Ok(false)=>"B".into(),Err(e)=>format!("E{e}")};
            let a=[kind,flag(2) as u32,flag(0) as u32,flag(4) as u32,flag(3) as u32,flag(1) as u32,flag(5) as u32];
            crate::observe::record(49,&a,&[],&response);
        }
    }
    fn locate(body:&[Node])->Result<&Node,String>{
        let plain=|n:&Node|matches!(n,Node::Plain);
        // LIVE
    }
    for n in 0..4{
        for mask in 0..16 {
            let mut body=vec![];
            let mut a=vec![];
            for bit in 0..3{
                let plain=mask&(1<<bit)!=0;
                let guard=!plain && bit==1;
                let fallback=mask&8!=0;
                body.push(if plain{Node::Plain}else if guard{Node::When{
                    then:(0..n).map(|_|Node::Match{}).collect(),
                    otherwise:if fallback{vec![Node::Plain]}else{vec![Node::Match{}]}
                }}else{Node::Match{}});
                a.extend([plain as u32,guard as u32,fallback as u32,n]);
            }
            let result=match locate(&body){
                Err(e)=>format!("E{e}"),
                Ok(node)=>if let Some(i)=body.iter().position(|x|std::ptr::eq(x,node)){format!("D{i}")}else{"G1".into()}
            };
            crate::observe::record(60,&a,&[],&result);
        }
    }
    fn check(prop:bool,live:bool,derived:bool,resource:bool,direct:bool,valid:bool,body:Vec<Site>,file:bool)->Result<bool,String>{
        let (node_span,node_file)=(1,true);
        // CHECK
    }
    struct Site(u32);
    impl Site{fn span(&self)->u32{self.0}}
    for mask in 0..256u32{
        let f=|i|mask&(1u32<<i)!=0u32;
        let n=if mask&32!=0 && mask&64==0{2}else{1};
        let body=(0..n).map(|_|Site(f(6)as u32)).collect();
        let response=match check(f(0),f(1),f(2),f(3),f(4),f(5),body,f(7)){
            Err(e)=>format!("E{e}"),Ok(true)=>"L".into(),Ok(false)=>"D".into()
        };
        let a=[f(0) as u32,f(1) as u32,f(2) as u32,f(3) as u32,f(4) as u32,f(5) as u32,n,f(6) as u32,f(7) as u32];
        crate::observe::record(48,&a,&["blocks"],&response);
    }
}

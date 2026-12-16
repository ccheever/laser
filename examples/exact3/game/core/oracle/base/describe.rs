use exact_game_core::authoring::*;
include!("describe_push.rs");

fn main() {
    let labels=["", "space::paths","Position","exact.position","x","ticks","Y","coords","slider","spawn::Tool","tower","media/a.png","alpha","β","src/assets.rs","state","Ready","render"];
    let mut at=0u64;
    let mut bytes=Vec::new();
    for label in labels {
        eprintln!("{}", at | ((label.len() as u64)<<32));
        bytes.extend_from_slice(label.as_bytes());
        at+=label.len() as u64;
    }
    bytes.extend([0xff,0x80,0,1]);
    for b in bytes {eprintln!("{b}");}
    let mut d=Description{format:FORMAT,hz:120,chance:u64::MAX-5,lists:vec![],columns:vec![],tools:vec![],nodes:vec![],assets:vec![]};
    println!("{}",d.digest());
    d.lists.push(Listed{id:990,path:labels[1].into()});
    let hint=|low:f64|Node::Hint{node:0,extent:Some([low,12.25]),step:Some(0.5),group:labels[7].into(),kind:labels[8].into()};
    let position=||Node::Record(111,vec![labels[2].into(),labels[3].into()],Form::Named,vec![
        Member{tag:73,name:labels[4].into(),node:5,defaulted:true,default:vec![0xff,0x80,0,1],unit:labels[5].into()},
        Member{tag:123,name:labels[6].into(),node:4,..Default::default()}
    ]);
    for node in [Node::Leaf(9),Node::Str(None),Node::Seq{item:1,cap:Some(u32::MAX)},Node::Array{item:0,n:31},
        Node::Option(3),hint(-0.),hint(0.),position(),position(),Node::Enum(765,vec![labels[15].into()],vec![
            Member{tag:4,name:labels[16].into(),node:6,..Default::default()}]),
        Node::Str(Some(0)),Node::Hint{node:0,extent:None,step:None,group:"".into(),kind:"".into()},
        hint(f64::NAN),hint(f64::NAN),Node::Leaf(9)] {
        println!("{}",d.push(node));
    }
    for (i,sort) in [Sort::Saved,Sort::SavedByEngine,Sort::Derived,Sort::DerivedByEngine,Sort::Look,Sort::Resource,Sort::Content].into_iter().enumerate() {
        let node=if (2..=4).contains(&i) {None} else {Some(6)};
        d.columns.push(Column{id:100+i as u64,list:0,name:labels[3].into(),short:labels[2].into(),sort,node});
    }
    for (i,role) in [Role::Args,Role::Input,Role::Params,Role::Row,Role::Look,Role::LookKey,Role::Commands].into_iter().enumerate() {
        d.tools.push(Tool{role,node:i as u32,path:labels[9].into()});
    }
    println!("{}",d.digest());
    let a=Declared{name:"tower",kind:255,code:true,path:"media/a.png",facts:&["alpha","β"],file:"src/assets.rs",line:33};
    let b=Declared{name:"render",kind:0,code:false,path:"",facts:&[],file:"src/assets.rs",line:u32::MAX};
    d.declare(&[a]);
    println!("{}",d.digest());
    d.declare(&[b]);
    let bytes=d.export();
    println!("{}",bytes.len());
    println!("{}",d.digest());
    for x in bytes { println!("{x}"); }
}

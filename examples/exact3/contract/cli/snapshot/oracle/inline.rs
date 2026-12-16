use exact_kernel_style::{Display,NodeType,PropId};
struct Props(&'static str,&'static str);
impl Props {
    fn str(&self,id:PropId)->Option<&str> {
        match id {
            PropId::Type=>Some(self.0),
            PropId::SemanticTag=>Some(self.1),
            _=>panic!("unexpected prop"),
        }
    }
}
struct Style {display:Display}
struct Node {node_type:NodeType, style:Style, props:Props}
impl Node {fn children(&self)->[u8;1] {[1]}}
include!("inline_body.rs");
fn main() {
    for (i,(w,h)) in SIZES.iter().enumerate(){
        println!("size\t{i}\t{}\t{}",(w*2.) as u32,(h*2.) as u32);
    }
    for hidden in [false,true] {
        for ty in NodeType::ALL {
            let tags:&[&str]=if matches!(ty, NodeType::View|NodeType::Pressable) {
                &["","main","section","header","footer","article","aside","other","div","mainx","x","xxxx","object","invalid","article!"]
            } else {&[""]};
            for &tag in tags {
                for role in ["","progress","progressbar","anything"] {
                    if role!="" && !matches!(ty,NodeType::View|NodeType::Pressable|NodeType::Text|NodeType::Image) {continue;}
                    let n=Node{node_type:ty,style:Style{display:if hidden{Display::None}else{Display::Flex}},props:Props(role,tag)};
                    let (descend,t,i,o)=step(&n);
                    println!("node\t{}\t{hidden}\t{role}\t{tag}\t{descend}\t{t}\t{i}\t{o}",ty as u32);
                }
            }
        }
    }
    for t in 0..=2 {for i in 0..=2 {for o in 0..=1 {
        println!("check\t{t}\t{i}\t{o}\t{}",accept(t,i,o));
    }}}
}

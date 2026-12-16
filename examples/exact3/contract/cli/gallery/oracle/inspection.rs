use contract_syntax::Span;
use exact_kernel_style::style_tree::{StyleNodeRef,StyleTree,StyleOp::*};
use exact_kernel_style::{Display,NodeType,PropId,StyleId,StyleProps};
#[path="abi/inspection.rs"] mod kview;
type ViewId=u32;
#[derive(Clone,Copy)]
struct Frame {x:f32,y:f32,width:f32,height:f32}
struct BakedSession(StyleTree,Vec<Frame>);
impl BakedSession {
    fn tree(&self)->&StyleTree { &self.0 }
    fn frame(&self,id:u32)->Frame { self.1[id as usize] }
}
include!("stock_view.in");
include!("inspection_adapter.rs");

include!("measurement.in");
fn main(){
    use NodeType::*;
    use PropId::{AccessibilityLabel as Label,AccessibilityRole as Role,Title,Placeholder,TestId,Type};
    type Spec=(NodeType,Vec<u32>,Vec<(PropId,&'static str)>,bool);
    let mut examples:Vec<Vec<Spec>>=vec![
        vec![],
        vec![(Pressable,vec![1,5,6,8],vec![(TestId,"go")],false),
             (Text,vec![2,3],vec![(PropId::Text,"  Hello ")],false),
             (Text,vec![],vec![(PropId::Text,"World\u{2003}")],false),
             (View,vec![4],vec![],false),
             (Text,vec![],vec![(PropId::Text,"ignore here")],false),
             (View,vec![],vec![(Label,"  第二  ")],false),
             (View,vec![7],vec![],true),
             (Text,vec![],vec![(PropId::Text,"hidden")],false),
             (View,vec![9],vec![],false),
             (Text,vec![],vec![(PropId::Text,"tail")],false)],
        vec![(ScrollView,vec![1],vec![(TestId,"scroll")],false),
             (List,vec![2],vec![(Role,"tab")],false),
             (TextInput,vec![],vec![(Label,"  "),(Title," title "),(Placeholder,"alt")],false)],
        vec![(Pressable,vec![],vec![],false),
             (TextInput,vec![],vec![(Placeholder,"  hint  ")],false),
             (Control,vec![],vec![(Type,"button"),(TestId,"empty")],false),
             (Text,vec![],vec![(PropId::Text,"   ")],false),
             (View,vec![],vec![(Label,"name"),(Title,"ignored")],false)],
    ];
    for kind in ["button","link","tab","radio","checkbox","range","switch","select","other",""] {
        examples.push(vec![(View,vec![],vec![(Role,kind)],false),
                           (Control,vec![],vec![(Type,kind)],false)]);
    }
    for (i,nodes) in examples.iter().enumerate() {
        let mut ops=Vec::new();
        let mut frames=Vec::new();
        let mut ids=Vec::new();
        let mut kids=Vec::new();
        for (j,(node_type,children,attrs,hidden)) in nodes.iter().enumerate(){
            let id=j as u32;
            ids.push(id);
            ops.push(CreateView{id,node_type:*node_type});
            for &(prop,s) in attrs {ops.push(SetProp{id,prop,value:s.into()});}
            if *hidden {
                let mut patch=Box::new(StyleProps::default());
                patch.mask.set(StyleId::Display);
                patch.display=Display::None;
                ops.push(SetStyle{id,patch});
            }
            kids.push(SetChildren{id,children:children.clone()});
            frames.push(Frame{x:if j==0 {0.0} else {10.25},y:-0.25,
                              width:if j==3 {0.0} else {101.0},height:20.81});
        }
        ops.extend(kids);
        let mut tree=StyleTree::new();
        tree.apply(&ops).unwrap();
        let mut runner=BakedSession(tree,frames);
        let span=Span::default();
        let width=if i%2==0 {99.0} else {100.0};
        if std::env::args().nth(1).as_deref()==Some("bench") {
            if i!=1 { continue }
            return measure("inspect layout",200,
                &||{let (a,d)=inspect_a11y(&runner,&ids,span);(a,d,inspect_overflows(&runner,&ids,width))},
                &||inspect_preview(&runner,&ids,span,width));
        }
        let (a,d)=inspect_a11y(&runner,&ids,span);
        let o=inspect_overflows(&runner,&ids,width);
        let got=inspect_preview(&runner,&ids,span,width);
        assert_eq!(got,(a,d,o),"case {i}");
        if i==2 {
            let specials=[-0.0,0.0,f32::INFINITY,f32::NEG_INFINITY,f32::NAN,f32::from_bits(1)];
            let mut seed=47u32;
            let mut draw=|| {seed=seed.wrapping_mul(1664525).wrapping_add(1013904223); f32::from_bits(seed)};
            let mut checked=0;
            let orig=runner.1[1];
            for j in 0..std::env::var("GALLERY_COUNT").ok().map(|s|s.parse::<usize>().unwrap()).unwrap_or(1_000_000) {
                let mut bits=[draw(),draw(),draw(),draw(),draw()];
                if j<30 {bits[j%5]=specials[j/5];}
                let [x,y,width,height,v]=bits;
                runner.1[1]=Frame{x,y,width,height};
                let got=inspect_preview(&runner,&ids,span,v);
                let (all,diag)=inspect_a11y(&runner,&ids,span);
                let overflow=inspect_overflows(&runner,&ids,v);
                assert_eq!(got,(all,diag,overflow),"seed 47 #{j} {:?}",bits.map(f32::to_bits));
                for val in bits {
                    let want=round1(val).to_bits();
                    let result=kview::cli_preview_round(val.to_bits()).unwrap();
                    assert_eq!(result,want,"round {:#x}",val.to_bits());
                }
                checked+=1;
            }
            runner.1[1]=orig;
            eprintln!("seed 47 frames {checked}");
        }
        let (rows,text)=view_loan(&runner,&ids);
        let mut state=Vec::<u32>::new();
        let mut dst=Vec::new();
        for &id in &ids {
            let node=runner.tree().node(id).unwrap();
            let mut flags=(is_hidden(runner.tree(),node) as u32)
                | ((inside_scroll(runner.tree(),node) as u32)<<1);
            let (a,d)=inspect_a11y(&runner,&[id],span);
            let o=inspect_overflows(&runner,&[id],width);
            flags |= ((!a.is_empty() as u32)<<2) | ((!d.is_empty() as u32)<<3) | ((!o.is_empty() as u32)<<4);
            let label=a.first().and_then(|r|r["label"].as_str()).unwrap_or("");
            let mut end=id+1;
            while (end as usize)<ids.len() {
                let mut at=runner.tree().node(end).unwrap().parent;
                while let Some(p)=at {
                    if p==id {break}
                    at=runner.tree().node(p).unwrap().parent;
                }
                if at!=Some(id) {break}
                end+=1;
            }
            state.extend([end,flags,dst.len() as u32,label.len() as u32]);
            dst.extend_from_slice(label.as_bytes());
        }
        println!("V\t{rows:?}\t{text:?}\t{}\t{state:?}\t{dst:?}",width.to_bits());
    }
    for v in [0.0,-0.0,0.05,-0.05,0.25,-0.25,100.11,100.15,0.049,f32::MAX,f32::INFINITY,f32::NEG_INFINITY,f32::from_bits(1),f32::from_bits(0xffe3b294),f32::from_bits(0x7f800001),f32::NAN] {
        let expected=round1(v).to_bits();
        assert_eq!(kview::cli_preview_round(v.to_bits()).unwrap(),expected);
        println!("N\t{}\t{expected}",v.to_bits());
    }
}

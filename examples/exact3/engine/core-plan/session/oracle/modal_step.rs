use exact_core_plan::vocab::PropId;
use exact_plan::{BindingKind,Value};
use std::collections::BTreeSet;
struct Binding {kind:BindingKind,id:u16,value:Option<Value>}
struct Node {bindings:Vec<Binding>}
struct Plan {nodes:Vec<Node>}
impl Plan {fn binding<'a>(&self,b:&'a Binding)->&'a Binding{b}}
fn literal_value(_:&Plan,b:&Binding)->Option<Value>{b.value.clone()}
include!("original_modal_step.rs");
fn row(k:usize)->Binding{
    let id=match k {
        0..=3=>PropId::SemanticTag as u16,
        4=>45,
        _=>PropId::Id as u16,
    };
    let kind=if k==3||k==5 {BindingKind::Style}else{BindingKind::Prop};
    let text=match k {
        0|3|4=>Some("dialog"),1=>Some("dialogs"),2=>None,5|6=>Some("a"),
        7=>Some("猫"),8=>Some(""),9=>Some("unused"),10=>Some("xyz"),
        11=>Some("a very long identifier outside the inline capacity"),_=>None,
    };
    let value=if k==13 {Some(Value::Number(4.))}else{text.map(Value::str)};
    Binding{kind,id,value}
}
pub(super) fn cases(){
    let carried=["a","猫","a","","xyz","a very long identifier outside the inline capacity"].map(String::from);
    for a in 0..14 {
        for b in 0..14 {
            for c in 0..14 {
                for split in [false,true] {
                    let p=if split {Plan{nodes:vec![Node{bindings:vec![row(0),row(a)]},Node{bindings:vec![row(b),row(c)]}]}}
                        else {Plan{nodes:vec![Node{bindings:vec![row(a),row(b),row(c)]}]}};
                    let mut raw=Vec::new();
                    for node in &p.nodes {
                        raw.push(node.bindings.len() as u8);
                        for v in &node.bindings {
                            raw.extend([u8::from(v.kind==BindingKind::Prop),v.id.try_into().unwrap()]);
                            if let Some(s)=v.value.as_ref().and_then(Value::as_str){
                                raw.push(s.len() as u8);
                                raw.extend_from_slice(s.as_bytes());
                            }else{raw.push(255);}
                        }
                    }
                    let mut names=String::new();
                    let mut ends=Vec::new();
                    for name in &carried {names.push_str(name);ends.push(names.len() as u64);}
                    raw.extend_from_slice(names.as_bytes());
                    let result=filter_open_modals(&p,&carried);
                    let keep:Vec<_>=carried.iter().map(|name|u64::from(result.contains(name))).collect();
                    assert_eq!(result,carried.iter().zip(&keep).filter(|(_,v)|**v!=0).map(|(s,_)|s.clone()).collect::<Vec<_>>());
                    super::record_bytes(&format!("modal_step_{a}_{}",u8::from(split)),244,&raw,
                        &ends,&[p.nodes.len() as u64],0,&keep);
                }
            }
        }
    }
}

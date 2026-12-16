// Use the original command and acknowledgement types from the pin.
extern crate self as input_k;
#[path="abi/commands.rs"]
#[allow(dead_code)]
pub mod commands;
mod state {
    include!("command_types.rs");
    include!("command_adapter.rs");
}
use state::{command_wire::Commands, HostCommand as C, RevealPosition as Position,
            RevealTarget, ShareRequest};
use exact_scene::Acknowledgement;

fn main() {
    let mut q=Commands::new();
    let id=exact_core::SlotId{slot:65535,generation:u32::MAX};
    let pos=Position::Align{block:1,inline:3,smooth:true};
    q.push(C::Focus("é\0🦀".into()));
    q.push(C::Reveal(RevealTarget::Row(id),Position::Offset(0x80000000)));
    q.push(C::Reveal(RevealTarget::Element("".into()),pos));
    q.push(C::Share(Some(Box::new(ShareRequest{
        origin:Some(0),title:"".into(),text:"🦀".into(),url:Some("".into()),
        pictures:vec!["one".into(),"two".into()],
    }))));
    let pending=q.resolve();
    assert!(matches!(&pending[..], [
        C::Focus(name),
        C::Reveal(RevealTarget::Row(row),Position::Offset(0x80000000)),
        C::Reveal(RevealTarget::Element(empty),p),C::Share(Some(r))
    ] if name=="é\0🦀" && *row==id && empty.is_empty() && *p==pos &&
        r.origin==Some(0) && r.title.is_empty() && r.text=="🦀" &&
        r.url.as_deref()==Some("") && r.pictures==["one","two"]));
    assert!(q.resolve().is_empty());

    let batch:Vec<C>=vec![
        C::SetScheme(2), C::Focus(0), C::Blur, C::FocusWindow, C::HideWindow,
        C::SetWindowOpacity(0x7fc00000), C::ExitFullscreen,
        C::RevealInsets(0,[i32::MIN,0,-1,i32::MAX]), C::Reveal(u32::MAX,pos),
        C::Share(None), C::ScrollBy(u32::MAX,[0x80000000,0x7f7fffff]),
        C::OpenUrl("file:ø\0🦀".into()), C::Share(Some(Box::new(ShareRequest{
            origin:None,title:"t".into(),text:"body".into(),url:None,
            pictures:vec![0,u32::MAX],
        }))),
    ];
    let ack=Acknowledgement::new(1,u64::MAX,7);
    let stale=Acknowledgement::new(1,u64::MAX,6);
    for command in &batch{q.resolved(command.clone())}
    q.bind(ack);
    q.resolved(C::OpenUrl("tail".into()));
    assert_eq!(q.drain(Some(stale),false),[C::OpenUrl("tail".into())]);
    assert!(q.drain(Some(stale),true).is_empty());
    assert_eq!(q.drain(Some(ack),false),batch);
    assert!(q.drain(Some(ack),false).is_empty());
    for command in &batch{q.resolved(command.clone())}
    q.bind(ack);
    for command in &batch{q.resolved(command.clone())}
    assert!(q.drain(Some(ack),true).is_empty());
    assert_eq!(q.drain(None,false),batch);
    assert!(q.drain(None,false).is_empty());
    println!("{} {}",pending.len(),batch.len());
}

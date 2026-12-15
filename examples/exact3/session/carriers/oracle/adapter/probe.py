from pathlib import Path
from install import overlay
import os
d=Path(os.environ["CARGO_TARGET_DIR"])/"probe"
s=overlay((Path(os.environ["RUST_TREE"])/"session/src/carried.rs").read_text())
(d/"overlay.rs").write_text(s)
pre=Path("oracle/trace.rs").read_text().split('include!("body.rs")')[0]
body=s[s.index("/// Development observation"):s.index("    /// Open a hostless")]+"}\n"
(d/"smoke.rs").write_text(pre+'mod ses_bindings {include!("channel.rs");}\n'+body+'''
fn main(){
    let mut c=CarrierChannel::new(Box::new(||Command::new("ok")));
    assert!(!c.is_pending());
    for key in 0..128 {
        assert!(c.carried.ask(key,CapabilityInfo {ticket:key},format!("s{key}"),vec![]).is_empty());
    }
    assert!(c.is_pending());
    c.cancel(1);
    let inbox=c.carried.inbox.clone();
    inbox.put(1,Heard::Answered(Answer{key:2,reply:Reply::Called(Ok(vec![7]))}));
    inbox.put(1,Heard::WriteFailed("bad".into()));
    inbox.put(1,Heard::Ended("exit".into()));
    assert_eq!(c.receive(Duration::ZERO)[0].0.ticket,2);
    let replies=c.receive(Duration::from_secs(1));
    assert_eq!(replies.len(),126);
    let Reply::Called(Err(f))=&replies[0].1 else {panic!()};
    assert_eq!(f.message,"s0: the carrier ended (bad; exit status: 17); the next call starts another");
    c.retire();
}
''')

// Additional test module in a scratch copy. Keep every reference body and
// original test intact. Observe real private methods through their owner.
use super::*;
use exact_session_host::{About, Applied, Completion, Through, Verdict};
use std::fmt::Write;

struct Fixture(About, u32, u32, bool, bool);
impl Host for Fixture {
    fn about(&self) -> &About { &self.0 }
    fn send(&mut self, r: Record) -> Answer { self.send_journaled(r).answer }
    fn send_journaled(&mut self, r: Record) -> JournalReceipt {
        let at = Revisions::default();
        let verdict = Verdict::ALL[self.2 as usize];
        let fail = || Err(Box::new(Diagnostic::new(ids::SESSION_REFUSED, "settlement")));
        let result = match r {
            Record::Url if self.3 => fail(),
            Record::Url => Ok(Answered::Url("/".into())),
            Record::Revisions => Ok(Answered::Revisions),
            Record::Requests => Ok(Answered::Requests(vec![])),
            Record::Close => Ok(Answered::Closed),
            _ if self.4 => fail(),
            Record::Reply{..} => Ok(Answered::Replied(verdict)),
            _ => Ok(Answered::Input { verdict, through: Through::Engine("typing fixture".into()) }),
        };
        let disposition = match self.1 {
            0 => JournalDisposition::Keep,
            1 => JournalDisposition::SecureType,
            _ => JournalDisposition::Omit,
        };
        JournalReceipt { answer: Answer {at,result}, disposition }
    }
}

fn reply() -> Completion {
    Completion::Response{status:200,headers:vec![],body:vec![]}
}

#[test]
fn harvest_hosting() {
    let plain=Sent::Record(Record::Press("read".into()));
    assert_eq!(plain.digest_input(),format!("{plain:?}"));
    for &expected in Verdict::ALL.iter() {
        let sent=Sent::Reply(0,reply(),expected);
        for &actual in Verdict::ALL.iter() {
            let result=sent.replayed(usize::MAX,JournalReceipt{
                answer:Answer{at:Revisions::default(),result:Ok(Answered::Replied(actual))},
                disposition:JournalDisposition::Keep,
            });
            if actual==expected {
                assert!(result.is_ok());
            } else {
                assert_eq!(result.err().unwrap(),format!("reply in event {} replayed as {actual:?}, expected {expected:?}",usize::MAX));
            }
        }
    }
    let mut out=String::new();
    let mut seed=91973_u64;
    for n in 0..80 {
        let mut bytes=vec![];
        for _ in 0..n {
            seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            bytes.push((seed>>32) as u8);
        }
        let initial=if n%3==0 {0} else {seed};
        let data=bytes.iter().map(|b|format!("{b:02x}")).collect::<String>();
        writeln!(out,"digest {initial} {} x{data}",crate::digest(initial,&bytes)).unwrap();
    }
    let dir=tempfile::tempdir().unwrap();
    for d in 0..3 {
        for v in [0,4,15,21] {
            for bad in [false,true] {
                for fail in [false,true] {
                    let hosts=Hosts::default().carrier("staged",Arc::new(move |_,_| {
                        Ok(Box::new(Fixture(About{
                            host:"staged".into(),design:String::new(),platform:None,refuses:vec![]
                        },d,v,bad,fail)))
                    }));
                    let mut r=Running::new(hosts,dir.path(),None,None);
                    if bad {
                        assert!(r.get("staged").is_err());
                        continue;
                    }
                    let held=r.get("staged").unwrap();
                    for verb in [5,4] {
                        let event=if verb==5 {
                            Record::Type{test_id:"secure".into(),text:"sample-outer-journal-8642".into()}
                        } else {Record::Press("continue".into())};
                        let before=held.journal.len();
                        let receipt=held.event(Sent::Record(event)).unwrap();
                        let action=match held.journal.get(before) {
                            Some(Sent::SecureType) if receipt.result.is_err()=>3,
                            Some(Sent::SecureType)=>2,
                            Some(_)=>1,
                            None=>0,
                        };
                        writeln!(out,"event {verb} {d} {} {v} {action}",if fail {u32::MAX} else {4}).unwrap();
                    }
                    held.remember(&[Work{capability:serde_json::from_value(serde_json::json!({
                        "session":1,"generation":1,"owner":0,"ticket":7,"kind":"OneShot"
                    })).unwrap(),target:"get".into(),method:"GET".into(),url:"/pending".into(),headers:vec![],body:vec![0x80],forced:false,cacheable:false}]);
                    let before=held.journal.len();
                    held.reply(0,reply()).unwrap();
                    let stored=match held.journal.get(before) {
                        Some(Sent::Reply(_,_,verdict))=>*verdict as u32,
                        _=>u32::MAX,
                    };
                    writeln!(out,"reply {d} {} {v} {stored}",if fail {u32::MAX} else {11}).unwrap();
                    for wanted in 0..=held.journal.len()+1 {
                        let first=held.first_secure_type.map_or(u64::MAX,|x|x as u64);
                        writeln!(out,"cut {first} {wanted} {}",held.ensure_replayable(wanted).is_err()).unwrap();
                    }
                }
            }
        }
    }
    let style=Record::SetStyle{test_id:"sample".into(),property:"opacity".into(),value:"0.5".into()};
    let token=Record::SetToken{name:"note.ink".into(),value:"#b91c1c".into(),range:None};
    for (tag,verb,sent) in [
        (0,21,Sent::Record(style.clone())),(0,20,Sent::Record(token.clone())),
        (2,21,Sent::Styled(style.clone(),"app.contract".into(),None)),
        (3,20,Sent::ReopenedToken(token.clone(),0)),(4,20,Sent::Inverse(token,0)),
        (4,21,Sent::Inverse(style,0)),(6,0,Sent::Carrier),(7,0,Sent::Selection(None)),
        (5,13,Sent::Reply(0,reply(),Verdict::Accepted)),(1,0,Sent::SecureType)
    ] {
        for (answer,v,result) in [
            (20,0,Answered::TokenSet(Applied::Kept)),(21,0,Answered::StyleSet(Applied::Kept)),
            (11,0,Answered::Replied(Verdict::Accepted)),(11,4,Answered::Replied(Verdict::Dropped)),
            (12,0,Answered::ReplyCommitRefused{cause:String::new()}),
            (13,0,Answered::ReplyRefused{cause:String::new()}),(8,0,Answered::Url("/".into()))
        ] {
            let admits=sent.admits(&result);
            let check=sent.replayed(2,JournalReceipt{answer:Answer{at:Revisions::default(),result:Ok(result)},disposition:JournalDisposition::Keep});
            let status=match check {
                Ok(_)=>0,
                Err(e) if e.contains("changed journal disposition")=>1,
                Err(e) if e.contains(", expected")=>3,
                Err(_)=>2,
            };
            writeln!(out,"admit {tag} {verb} {answer} {v} {admits} {} {status}",sent.is_edit()).unwrap();
        }
    }
    let unique=out.lines().collect::<std::collections::BTreeSet<_>>();
    std::fs::write(std::env::var_os("HOST_VECTORS").unwrap(),unique.into_iter().collect::<Vec<_>>().join("\n")+"\n").unwrap();
}

#[test]
fn restored_routes() {
    fn item(ticket:u64, generation:u64)->Work<CapabilityInfo> {
        Work{capability:CapabilityInfo{session:1,generation,owner:2,ticket,kind:exact_engine_api::Kind::OneShot},
             target:"get".into(),method:"GET".into(),url:"/pending".into(),
             headers:vec![("a".into(),"b".into()),("a".into(),"".into())],
             body:vec![0,128],forced:false,cacheable:false}
    }
    let dir=tempfile::tempdir().unwrap();
    let hosts=Hosts::default().carrier("staged",Arc::new(|_,_| {
        Ok(Box::new(Fixture(About{host:"staged".into(),design:String::new(),platform:None,refuses:vec![]},0,0,false,false)))
    }));
    let mut r=Running::new(hosts,dir.path(),None,None);
    assert!(matches!(r.why_build("bad"),Err(s) if s=="name a target as <host>/publication"));
    assert!(matches!(r.why_build("missing/publication"),Err(s) if s.contains("open `missing`")));
    let mut wait=Until::Presented(None);
    r.admit_wait("staged",&mut wait).unwrap();
    assert!(matches!(wait,Until::Presented(Some(0))));
    assert!(matches!(r.holds("staged",&wait),Hold::Met(_)));
    assert!(matches!(r.holds("staged",&Until::Presented(Some(1))),Hold::Pending(_)));
    assert!(matches!(r.holds("staged",&Until::Settled(7)),Hold::Pending(_)));
    let held=r.get("staged").unwrap();
    assert_eq!(held.checkpoint(0),api::checkpoint(0,crate::digest(0,b"staged")));
    // The linked test splits this event across multiple ABI loans.
    let sent=Sent::Record(Record::Press("abc".repeat(40)));
    let digest=crate::digest(crate::digest(0,b"staged"),sent.digest_input().as_bytes());
    held.publish(sent,Reached::default());
    assert_eq!(held.checkpoint(1),api::checkpoint(1,digest));
    let before=[item(7,1),item(2,1),item(3,1),item(7,2)];
    let mut after=[item(7,3),item(2,3),item(3,3),item(7,4)];
    after[1].cacheable=true;
    after[2].headers.reverse();
    held.aliases=RestoredReleases::verified(&before,&after);
    held.remember(&after);
    held.remember(&after);
    assert_eq!(held.released.len(),4);
    for (i,expected) in [None,Some(1),None,Some(3)].into_iter().enumerate() {
        assert_eq!(held.release_position(&before[i].capability),expected);
    }
    held.aliases.publish(&mut after);
    assert_eq!(after.map(|r|r.capability.generation),[3,1,3,2]);
    assert!(matches!(r.holds("staged",&Until::Settled(7)),Hold::Met(_)));
}

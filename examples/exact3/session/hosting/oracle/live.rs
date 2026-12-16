// The observer receives only decision inputs. Neither typed strings nor
// capability material is written into the log.
fn capture(row: String) {
    use std::io::Write;
    let thread = std::thread::current();
    let test = thread.name().filter(|s|s.starts_with("hosts::")).unwrap_or("worker");
    let path = std::env::var_os("HOST_TRACE").unwrap();
    let mut out = std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap();
    out.write_all(format!("{test}\t{row}\n").as_bytes()).unwrap();
}

impl Sent {
    pub(super) fn admits(&self, answer:&Answered)->bool {
        let admitted=self.reference_admits(answer);
        let (tag,verb)=self.projection();
        let (a,v,opened)=project(Some(answer));
        capture(format!("admits {tag} {verb} {a} {v} {opened} {admitted}"));
        admitted
    }

    pub(super) fn is_edit(&self)->bool {
        let edit=self.reference_is_edit();
        let (tag,verb)=self.projection();
        capture(format!("edit {tag} {verb} {edit}"));
        edit
    }

    pub(super) fn replayed(&self,index:usize,receipt:JournalReceipt)->Result<Answer,String> {
        let (tag,_)=self.projection();
        let expected=match self {Self::Reply(_,_,v)=>*v as u32,_=>0};
        let (a,v,_)=project(receipt.answer.result.as_ref().ok());
        let d=receipt.disposition as u32;
        let result=self.reference_replayed(index,receipt);
        let status=match &result {
            Ok(_)=>0,
            Err(e) if e.contains("changed journal disposition")=>1,
            Err(e) if e.contains(", expected")=>3,
            Err(_)=>2,
        };
        capture(format!("replay {tag} {expected} {d} {a} {v} {status}"));
        result
    }
}

impl Held {
    pub(super) fn ensure_replayable(&self,n:usize)->Result<(),String> {
        let result=self.reference_ensure_replayable(n);
        capture(format!("barrier {} {n} {} {}",self.first_secure_type.unwrap_or(0),self.first_secure_type.is_some(),result.is_err()));
        result
    }
}

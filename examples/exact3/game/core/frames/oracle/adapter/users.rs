#[allow(unsafe_code, unused_imports, dead_code)]
mod users {
    #[link(name="users",kind="static")]
    extern "C" {}
    include!(env!("USERS_ABI"));
}

#[derive(Default)]
pub(super) struct Readers(std::cell::RefCell<Option<(users::host::Session,Vec<u32>)>>);
impl Clone for Readers {
    fn clone(&self) -> Self { Self::default() }
}
fn projection(dep: Dep) -> (u32,u64,u64) {
    match dep {
        Dep::Row(i,j) => (0,i as u64,j.into()),
        Dep::Column(i) => (1,i as u64,0),
        Dep::Resource(i) => (2,i as u64,0),
        #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
        Dep::Look(i,j) => (3,i,j),
        Dep::Life(i) => (4,i.into(),0),
        Dep::Lives => (5,0,0),
        Dep::Epoch(i) => (6,i.into(),0),
        Dep::Tick => (7,0,0),
        Dep::Revision => (8,0,0),
        Dep::Reset => (9,0,0),
        Dep::Before((hi,lo)) => (10,(u64::from(hi)<<32)|u64::from(lo),0),
    }
}
impl Group {
    pub(super) fn publish_users(&self, installed: bool) {
        if self.readers.0.borrow().is_some() { return; }
        let mut session = users::host::Session::new(1).unwrap();
        session.create(0).unwrap();
        let mut bank=Vec::new();
        for &(dep,scope) in self.users.keys() {
            let (tag,a,b)=projection(dep);
            bank.extend([u64::from(scope),u64::from(tag),a,b]);
        }
        assert!(session.load(0,&bank,installed).unwrap());
        self.readers.0.replace(Some((session,vec![0;bank.len()/4])));
    }
    pub(super) fn invalidate_users(&self) {
        self.readers.0.borrow_mut().take();
    }
    pub(super) fn select(&self, dep: Dep, now: u64, scopes: &Scopes, targets: &mut Vec<u32>) {
        // Proof clones have fresh private banks. A live group prepares
        // its projection once at publication, before the next lookup.
        self.publish_users(scopes.wake.is_some());
        let mut owner=self.readers.0.borrow_mut();
        let (session,ids)=owner.as_mut().unwrap();
        let (tag,a,b)=projection(dep);
        let mut work=[0];
        let n=session.select(0,tag,a,b,now,scopes.fault(PresentFault::ScanResourceUsers),ids,&mut work).unwrap();
        let selected=&ids[..n as usize];
        if scopes.fault(PresentFault::AllocateResourceWalk) {
            targets.extend(std::hint::black_box(selected.to_vec()));
        } else {
            targets.extend_from_slice(selected);
        }
        scopes.count(|c| c.user_steps+=work[0]);
    }
}

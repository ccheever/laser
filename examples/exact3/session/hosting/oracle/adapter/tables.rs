// Borrow each field in ABI-sized pieces. A length prefix for every
// header name and value preserves order, duplicates and empty fields.
fn same_request(a:&Work<CapabilityInfo>,b:&Work<CapabilityInfo>)->bool {
    fn headers(work:&Work<CapabilityInfo>)->Vec<u8>{
        let mut buffer=Vec::new();
        for (name,value) in &work.headers {
            for field in [name,value] {
                buffer.extend_from_slice(&(field.len() as u64).to_le_bytes());
                buffer.extend_from_slice(field.as_bytes());
            }
        }
        buffer
    }
    let ah=headers(a);
    let bh=headers(b);
    let mut left=[a.target.as_bytes(),a.method.as_bytes(),a.url.as_bytes(),ah.as_slice(),&a.body];
    let mut right=[b.target.as_bytes(),b.method.as_bytes(),b.url.as_bytes(),bh.as_slice(),&b.body];
    loop {
        fn part<'a>(x:&mut &'a [u8])->&'a [u8] {
            let (page,rest)=(*x).split_at(x.len().min(u32::MAX as usize));
            *x=rest;
            page
        }
        let [at,am,au,ah,ab]=left.each_mut().map(part);
        let [bt,bm,bu,bh,bb]=right.each_mut().map(part);
        if !k::host_same_request(at,am,au,ah,ab,a.forced,bt,bm,bu,bh,bb,b.forced).unwrap() {return false}
        if left.iter().chain(&right).all(|s|s.is_empty()){return true}
    }
}

fn restored(c:k::SesCapability)->CapabilityInfo {
    use exact_engine_api::{Kind,Recovery};
    let kind=match c.kind {
        0=>Kind::OneShot,
        1=>Kind::Subscription,
        2=>Kind::Durable(Recovery::Idempotent),
        3=>Kind::Durable(Recovery::Unknown),
        _=>unreachable!(),
    };
    CapabilityInfo{session:c.session,generation:c.generation,owner:c.owner,ticket:c.ticket,kind}
}

fn remember_releases(released:&mut Vec<k::SesCapability>,work:&[Work<CapabilityInfo>]) {
    for item in work {
        let count=u32::try_from(released.len()).unwrap();
        released.push(Default::default());
        let size=k::ses_host_observe(released,count,&capability(&item.capability)).unwrap();
        assert!(size<=released.len() as u64);
        released.truncate(size as usize);
    }
}

#[derive(Default)]
struct RestoredReleases {
    rows:Vec<k::SesHostAlias>,
}

impl RestoredReleases {
    fn verified(before:&[Work<CapabilityInfo>],after:&[Work<CapabilityInfo>])->Self {
        let mut rows=vec![Default::default(); before.len().min(after.len())];
        let mut count=0;
        for (a,b) in before.iter().zip(after) {
            let n=k::ses_host_link(&mut rows,count,&capability(&a.capability),
                                   &capability(&b.capability),same_request(a,b)).unwrap();
            count=u32::try_from(n).unwrap();
        }
        rows.truncate(count as usize);
        Self{rows}
    }

    fn issued(&self,claimed:&CapabilityInfo)->k::SesCapability {
        k::ses_host_translate(&self.rows,&capability(claimed),false).unwrap()
    }

    fn publish(&self,work:&mut [Work<CapabilityInfo>]) {
        for item in work {
            item.capability=restored(k::ses_host_translate(&self.rows,&capability(&item.capability),true).unwrap());
        }
    }
}

#[derive(Default)]
struct Points {
    events:Vec<k::SesSent>,
    edits:Vec<k::SesAcceptedEdit>,
    points:Vec<k::SesHostPoint>,
    cursors:Vec<k::SesHostCursor>,
}

fn cursor(p:Option<ReplayPoint>)->k::SesHostCursor {
    p.map_or_else(Default::default,|p|k::SesHostCursor{
        events:p.events as u64,edits:p.edits as u64,pending:p.pending_calls as u32,
    })
}

impl Points {
    fn new(digest:u64,initial:Option<ReplayPoint>)->Self {
        let point=k::ses_host_initial(digest,initial.map_or(0,|p|p.answer),0).unwrap();
        Self{events:vec![],edits:vec![],points:vec![point],cursors:vec![cursor(initial)]}
    }

    fn replay(&self,n:usize)->(ReplayPoint,usize) {
        let c=self.cursors[n];
        let p=self.points[n];
        (ReplayPoint{events:c.events as usize,edits:c.edits as usize,
                     answer:p.answer,pending_calls:c.pending!=0},p.released as usize)
    }

    fn append(&mut self,tag:u32,input:&str,observed:bool,at:Option<ReplayPoint>,released:usize) {
        let n=u32::try_from(self.events.len()).unwrap();
        self.events.push(Default::default());
        self.points.push(Default::default());
        self.cursors.push(Default::default());
        let row=k::SesSent{tag,payload:n+1};
        let status=k::ses_host_commit(&mut self.events,&mut self.points,&mut self.cursors,n,row,
            input.as_bytes(),observed,at.map_or(0,|p|p.answer),u32::try_from(released).unwrap(),&cursor(at)).unwrap();
        assert_eq!(status,0);
    }
}

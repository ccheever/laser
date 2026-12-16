use ses_bindings::ffi as k;

fn record_tag(record:&Record)->u32 {
    match record {
        Record::Build=>0,
        Record::State(_)=>1,
        Record::StyleTrace{..}=>2,
        Record::Open(_)=>3,
        Record::Press(_)=>4,
        Record::Type{..}=>5,
        Record::Back=>6,
        Record::Scroll{..}=>7,
        Record::Clock{..}=>8,
        Record::Texts(_)=>9,
        Record::Url=>10,
        Record::Requests=>11,
        Record::Cancelled=>12,
        Record::Reply{..}=>13,
        Record::Inspect(_)=>14,
        Record::PublishedSite(_)=>15,
        Record::SelectNode(_)=>16,
        Record::Selected{..}=>17,
        Record::Mounted(_)=>18,
        Record::MountedAt{..}=>19,
        Record::SetToken{..}=>20,
        Record::SetStyle{..}=>21,
        Record::Style{..}=>22,
        Record::Revisions=>23,
        Record::ReplayDrafts=>24,
        Record::Relaunch=>25,
        Record::Close=>26,
    }
}

fn capability(c:&CapabilityInfo)->k::SesCapability {
    use exact_engine_api::{Kind,Recovery};
    let kind=match c.kind {
        Kind::OneShot=>0,
        Kind::Subscription=>1,
        Kind::Durable(Recovery::Idempotent)=>2,
        Kind::Durable(Recovery::Unknown)=>3,
    };
    k::SesCapability{session:c.session,generation:c.generation,owner:c.owner,kind,ticket:c.ticket}
}

#[derive(Default)]
struct Index {
    rows:Vec<k::SesHostRelease>,
    buckets:Vec<u32>,
}
impl Index {
    fn remember(&mut self,c:&CapabilityInfo,n:usize)->bool {
        let count=u32::try_from(n).unwrap();
        if n==self.rows.len() {
            let size=(n+1).next_power_of_two();
            self.rows.resize(size,Default::default());
            self.buckets.resize(size,0);
            assert!(k::ses_host_reindex(&mut self.rows,&mut self.buckets,count).unwrap());
        }
        let position=k::ses_host_remember(&mut self.rows,&mut self.buckets,count,&capability(c),true).unwrap();
        assert!(position!=0 && position!=u32::MAX);
        position==count+1
    }
}

#[derive(Default)]
struct Points {
    events:Vec<k::SesSent>,
    points:Vec<k::SesHostPoint>,
}
impl Points {
    fn append(&mut self, n:usize, initial:u64, tag:u32, input:&str, observed:bool, answer:u64, released:usize)->k::SesHostPoint {
        if self.points.is_empty() {
            self.points.push(k::ses_host_initial(initial,answer,0).unwrap());
        }
        self.events.resize(n+1,Default::default());
        self.points.resize(n+2,Default::default());
        let row=k::SesSent{tag,payload:u32::try_from(n+1).unwrap()};
        let status=k::ses_host_append(&mut self.events,&mut self.points,n as u32,row,input.as_bytes(),observed,answer,u32::try_from(released).unwrap()).unwrap();
        assert_eq!(status,0);
        self.points[n+1]
    }
}

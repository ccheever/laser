use std::cell::Cell;
struct Plan {router:Option<()>,bits:u32,log:Cell<u64>}
impl Plan {
    fn has(&self,k:u32)->bool {self.bits&k!=0}
    fn hit(&self,k:u64){self.log.set(self.log.get()*16+k);}
}
struct Routes<'a>{p:&'a Plan}
impl Routes<'_>{
    fn launch_refusal(&self)->Option<&str>{
        self.p.hit(5);
        self.p.has(128).then_some("warning")
    }
}
type Launch=for<'a> fn(&'a Plan,&str)->Result<(Routes<'a>,u32),String>;
type Check=fn(&Plan,&Routes<'_>,&u32)->bool;
#[derive(Clone,Copy)]
struct RouteLinks {launch:Launch,router:Check,location:Option<Check>}
struct Links {routes:Option<RouteLinks>}
include!("original_router_admits.rs");
fn launch<'a,const KIND:u32>(p:&'a Plan,_:&str)->Result<(Routes<'a>,u32),String>{
    p.hit(KIND.into());
    if p.has(8){Err("launch".into())}else{Ok((Routes{p},KIND))}
}
fn original(p:&Plan)->Result<[u64;3],String>{
    let links=Links{routes:p.has(2).then_some(RouteLinks{
        launch:launch::<1>,router:|p,_,_|{p.hit(3);p.has(16)},
        location:p.has(32).then_some(|p,_,_|{p.hit(4);p.has(64)}),
    })};
    let launch_rooted:Option<Launch>=p.has(4).then_some(launch::<2>);
    let location="/";
    include!("original_router_launch.rs")
}
pub(super) fn cases(){
    for bits in 0u32..256 {
        let p=Plan{router:(bits&1!=0).then_some(()),bits,log:Cell::new(0)};
        let reply=original(&p);
        let status=match reply.as_ref().err().map(String::as_str) {
            None=>0,
            Some("link the declared router")=>6,
            Some("launch")=>7,
            Some("the route link refuses the launch router")=>8,
            _=>panic!("{reply:?}"),
        };
        let [routes,initial,journal]=reply.unwrap_or_default();
        super::record(&format!("router_step_{}",bits/32),241,"",&[],&[bits.into()],0,
            &[status,p.log.get(),routes,initial,journal]);
    }
}

// Compare the package snapshot with the same owned access and route inputs.
// The timer includes cloning, conversion, emission and dropping the result.
// The meter runs in a separate executable and counts Rust allocator requests.
METER
mod bridge {
    include!("abi/packages.rs");
    BRIDGE
}
mod maps {
    use std::{collections::{BTreeMap,BTreeSet},path::{Path,PathBuf}};
    #[derive(Default,Clone,Debug,PartialEq)]
    struct Graph(Vec<u8>);
    impl Graph {fn bytes(&self)->&[u8]{&self.0}}
    #[derive(Default,Clone,Debug,PartialEq)]
    pub struct Packages {
        purposes:BTreeMap<String,String>,routes:BTreeMap<String,String>,callbacks:BTreeSet<String>,
        legacy:Vec<PathBuf>,provider_rows:Vec<u8>,operations:Vec<u8>,commands:String,bindings:String,
        lock:PathBuf,graph:Graph,legacy_root:Option<PathBuf>,receipt:Option<Vec<u8>>,calls:bool,views:bool,
    }
    #[derive(Clone)]
    struct Access {purposes:BTreeMap<String,String>,schemes:BTreeSet<String>}
    FRAMING
    ADAPTER
    pub struct Inputs {empty:Packages,providers:Vec<Access>}
    impl Inputs {
        pub fn new(n:usize)->Self{
            let mut empty=Packages::default();
            let mut providers=vec![];
            empty.lock="Package.resolved".into();
            for i in 0..n{
                let scheme=format!("app-{}",i%((n+1)/2));
                let name=format!("permission-{}",i%((n+2)/3));
                providers.push(Access{purposes:BTreeMap::from([(name,format!("display-{i}"))]),
                    schemes:BTreeSet::from([scheme])});
                empty.routes.insert(format!("app-{i}"),format!("/route/{i}"));
            }
            Self{empty,providers}
        }
        pub fn rust(&self)->Packages {
            let mut result=self.empty.clone();
            for access in self.providers.clone(){
                ACCESS_BODY
            }
            RETAIN_BODY
            result
        }
        pub fn port(&self)->Packages {
            let mut result=self.empty.clone();
            let mut purposes=vec![];
            let mut callbacks=vec![];
            for access in self.providers.clone(){
                ADAPTER_ACCESS
            }
            emit_maps(&mut result,&purposes,&callbacks,None).unwrap();
            result
        }
    }
}
#[cfg(not(meter))]
fn elapsed(count:usize,build:impl Fn()->maps::Packages)->u128 {
    let t=std::time::Instant::now();
    for _ in 0..count {std::hint::black_box(build());}
    t.elapsed().as_nanos()
}
fn main(){
    for n in [1,12,48]{
        let inputs=maps::Inputs::new(n);
        assert_eq!(inputs.rust(),inputs.port());
        #[cfg(meter)]
        println!("[{n},{:?},{:?}]",bytes::measure(||inputs.port()),bytes::measure(||inputs.rust()));
        #[cfg(not(meter))]
        {
            let count=12000/n;
            for i in 0..17{
                let k=||elapsed(count,||inputs.port());
                let r=||elapsed(count,||inputs.rust());
                let (a,b)=if i%2==0 {(k(),r())}else{let y=r();(k(),y)};
                println!("[{n},{count},{a},{b}]");
            }
        }
    }
}

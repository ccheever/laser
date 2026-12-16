// Each field below lives with its owning Rust object. Borrowed payloads
// never outlive that object. All addresses in K are local slot numbers.
type Session=publish_k::view::host::Session;
pub(super) fn session()->Session {
    let mut k=Session::new(1).unwrap();
    k.create(0).unwrap();
    k
}
pub(super) struct Loans {
    session:core::cell::RefCell<Session>,
    #[cfg(not(target_os="android"))]
    registered:Option<RowPairConfig>,
}
impl Loans {
    pub(super) fn new(generation:u32)->Self {
        let mut k=session();
        assert!(k.open(0,generation).unwrap());
        Self {session:core::cell::RefCell::new(k),#[cfg(not(target_os="android"))] registered:None}
    }
    #[cfg(not(target_os="android"))]
    pub(super) fn register(&mut self,windows:bool,config:Option<RowPairConfig>) {
        let tag=match config {
            None=>0,
            Some(c) if core::ptr::fn_addr_eq(c.collect, RowPairConfig::DEFAULT.collect)=>1,
            Some(_)=>2,
        };
        let id=self.session.get_mut().register(0,windows,tag).unwrap();
        self.registered=if id==2 {config} else {None};
    }
    #[cfg(not(target_os="android"))]
    pub(super) fn collector(&self,indexed:bool)->Option<RowPairConfig>{
        match self.session.borrow_mut().request(0,indexed).unwrap() {
            0=>None,
            1 if !indexed=>Some(RowPairConfig::DEFAULT),
            2 if indexed=>Some(RowPairConfig::DEFAULT),
            3=>Some(self.registered.expect("registered collector")),
            _=>unreachable!(),
        }
    }
    pub(super) fn offer(&mut self,generation:u32,kind:u32,base:bool,p:&publication::Projection)->u32{
        #[cfg(exact_native)]
        let nav=p.nav.is_some();
        #[cfg(not(exact_native))]
        let nav=false;
        let id=self.session.get_mut().offer(0,generation,kind,base,cfg!(exact_native),nav,p.stacking_inputs.is_some()).unwrap();
        assert_ne!(id,0);
        id
    }
    pub(super) fn accept<T,E>(&mut self,id:u32,encoded:Result<T,E>)->Result<T,E>{
        let k=self.session.get_mut();
        match (k.finish(0,id,encoded.is_ok()).unwrap(),encoded) {
            (2,Ok(result)) if k.active(0).unwrap()==id=>Ok(result),
            (1,Err(error))=>Err(error),
            _=>panic!("invalid publication loan"),
        }
    }
}

#[cfg(not(exact_core_no_std))]
pub(super) struct Commands<T,const RESOLVED:bool> {
    k:Session,
    payloads:Vec<T>,
}
#[cfg(not(exact_core_no_std))]
impl<T,const RESOLVED:bool> Default for Commands<T,RESOLVED>{
    fn default()->Self{Self{k:session(),payloads:Vec::new()}}
}
#[cfg(not(exact_core_no_std))]
impl<I,T,const R:bool> Commands<HostCommand<I,T>,R>{
    pub(super) fn push(&mut self,c:HostCommand<I,T>){
        use HostCommand::*;
        let tag=match &c {SetScheme(_)=>0,Focus(_)=>1,Blur=>2,FocusWindow=>3,HideWindow=>4,
            SetWindowOpacity(_)=>5,ExitFullscreen=>6,RevealInsets(..)=>7,Reveal(..)=>8,
            Share(_)=>9,ScrollBy(..)=>10,OpenUrl(_)=>11};
        let id=u32::try_from(self.payloads.len()+1).unwrap();
        assert!(self.k.add(0,R,tag,0,id).unwrap());
        self.payloads.push(c);
    }
}
#[cfg(not(exact_core_no_std))]
impl<T> Commands<T,false>{
    pub(super) fn resolve(&mut self)->Vec<T>{
        let n=self.k.resolve(0).unwrap();
        self.payloads.drain(..n as usize).collect()
    }
}
#[cfg(not(exact_core_no_std))]
impl<T> Commands<T,true>{
    pub(super) fn ready(&mut self)->bool{self.k.available(0).unwrap()!=0}
    pub(super) fn bind(&mut self,h:exact_scene::Acknowledgement){
        let grant=self.k.freeze(0,h.session,h.generation,h.revision).unwrap();
        let retired=grant.checked_sub(1).expect("nonempty command flight");
        self.payloads.drain(..retired as usize);
    }
    pub(super) fn matches(&mut self,h:exact_scene::Acknowledgement)->bool{
        self.k.matches(0,h.session,h.generation,h.revision).unwrap()
    }
    pub(super) fn take(&mut self,h:Option<exact_scene::Acknowledgement>,refused:bool)->Vec<T>{
        let (s,g,r)=h.map_or((0,0,0),|a|(a.session,a.generation,a.revision));
        let span=self.k.take(0,s,g,r,refused).unwrap();
        let start=(span>>32) as usize;
        self.payloads.drain(start..start+span as u32 as usize).collect()
    }
}

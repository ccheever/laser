#[cfg(not(exact_core_no_std))]
pub(super) mod command_wire {
    use super::*;
    use exact_scene::Acknowledgement;
    type Bytes = Vec<u8>;

    trait Wire: Sized {
        fn put(self, b: &mut Bytes);
        fn get(b: &mut &[u8]) -> Self;
        fn target(self,b:&mut Bytes)->u32{self.put(b);0}
        fn from_target(_:u32,b:&mut &[u8])->Self{Self::get(b)}
    }
    impl Wire for u32 {
        fn target(self,_:&mut Bytes)->u32{self}
        fn from_target(n:u32,_:&mut &[u8])->Self{n}
        fn put(self,b:&mut Bytes){b.extend(self.to_le_bytes())}
        fn get(b:&mut &[u8])->Self{
            let (n,rest)=b.split_at(4); *b=rest;
            Self::from_le_bytes(n.try_into().unwrap())
        }
    }
    impl Wire for String {
        fn put(self,b:&mut Bytes){u32::try_from(self.len()).unwrap().put(b); b.extend(self.into_bytes())}
        fn get(b:&mut &[u8])->Self{
            let n=u32::get(b) as usize;
            let (text,rest)=b.split_at(n); *b=rest;
            String::from_utf8(text.to_vec()).unwrap()
        }
    }
    impl Wire for RevealTarget {
        fn put(self,b:&mut Bytes){
            match self{
                Self::Element(name)=>{0u32.put(b); name.put(b)}
                Self::Row(id)=>{1u32.put(b); id.slot.put(b); id.generation.put(b)}
            }
        }
        fn get(b:&mut &[u8])->Self{
            match u32::get(b){
                0=>Self::Element(String::get(b)),
                1=>Self::Row(exact_core::SlotId{slot:u32::get(b),generation:u32::get(b)}),
                _=>unreachable!(),
            }
        }
    }
    impl Wire for RevealPosition {
        fn put(self,b:&mut Bytes){
            match self{
                Self::Align{block,inline,smooth}=>{0u32.put(b); b.extend([block,inline,smooth as u8])}
                Self::Offset(n)=>{1u32.put(b); n.put(b)}
            }
        }
        fn get(b:&mut &[u8])->Self{
            if u32::get(b)!=0{return Self::Offset(u32::get(b))}
            let (v,rest)=b.split_at(3); *b=rest;
            Self::Align{block:v[0],inline:v[1],smooth:v[2]!=0}
        }
    }
    pub(in crate) struct Commands(input_k::commands::host::Session);
    impl Commands {
        pub(in crate) fn new()->Self{
            let mut k=input_k::commands::host::Session::new(1).unwrap();
            k.create(0).unwrap();
            assert!(k.init(0).unwrap());
            Self(k)
        }
        fn add<I:Wire,T:Wire>(&mut self,ready:bool,c:HostCommand<I,T>){
            let mut bytes=Vec::new();
            let b=&mut bytes;
            let (tag,target)=match c {
                HostCommand::SetScheme(v)=>(0,v as u32),
                HostCommand::Focus(id)=>(1,id.target(b)),
                HostCommand::Blur=>(2,0),
                HostCommand::FocusWindow=>(3,0),
                HostCommand::HideWindow=>(4,0),
                HostCommand::SetWindowOpacity(v)=>(5,v),
                HostCommand::ExitFullscreen=>(6,0),
                HostCommand::RevealInsets(id,edges)=>{
                    let n=id.target(b);for e in edges{(e as u32).put(b)} (7,n)
                }
                HostCommand::Reveal(id,pos)=>{let n=id.target(b);pos.put(b);(8,n)}
                HostCommand::Share(None)=>(9,0),
                HostCommand::Share(Some(r))=>{
                    u32::from(r.origin.is_some()).put(b);
                    if let Some(n)=r.origin{n.put(b)}
                    r.title.put(b);r.text.put(b);
                    u32::from(r.url.is_some()).put(b);
                    if let Some(s)=r.url{s.put(b)}
                    u32::try_from(r.pictures.len()).unwrap().put(b);
                    for p in r.pictures{p.put(b)}
                    (9,1)
                }
                HostCommand::ScrollBy(id,[x,y])=>{let n=id.target(b);x.put(b);y.put(b);(10,n)}
                HostCommand::OpenUrl(url)=>{url.put(b);(11,0)}
            };
            assert!(self.0.add(0,ready,tag,target,b).unwrap());
        }
        fn batch<I:Wire,T:Wire>(&mut self,ready:bool,count:u32)->Vec<HostCommand<I,T>>{
            (0..count).map(|i|{
                let mut bytes=vec![0;self.0.width(0,ready,i).unwrap() as usize];
                let key=self.0.packet(0,ready,i,&mut bytes).unwrap();
                let n=(key>>32) as u32;
                let b=&mut bytes.as_slice();
                let value=match key as u32-1 {
                    0=>HostCommand::SetScheme(n as u8),
                    1=>HostCommand::Focus(I::from_target(n,b)),
                    2=>HostCommand::Blur,
                    3=>HostCommand::FocusWindow,
                    4=>HostCommand::HideWindow,
                    5=>HostCommand::SetWindowOpacity(n),
                    6=>HostCommand::ExitFullscreen,
                    7=>HostCommand::RevealInsets(T::from_target(n,b),core::array::from_fn(|_|u32::get(b) as i32)),
                    8=>HostCommand::Reveal(T::from_target(n,b),RevealPosition::get(b)),
                    9 if n==0=>HostCommand::Share(None),
                    9=>HostCommand::Share(Some(Box::new(ShareRequest{
                        origin:(u32::get(b)!=0).then(||u32::get(b)),
                        title:String::get(b),text:String::get(b),
                        url:(u32::get(b)!=0).then(||String::get(b)),
                        pictures:(0..u32::get(b)).map(|_|I::get(b)).collect(),
                    }))),
                    10=>HostCommand::ScrollBy(I::from_target(n,b),[u32::get(b),u32::get(b)]),
                    11=>HostCommand::OpenUrl(String::get(b)),
                    _=>unreachable!(),
                };
                assert!(b.is_empty(),"ready={ready} i={i} packet={key} trailing={b:?}");
                value
            }).collect()
        }
        pub(in crate) fn push(&mut self,c:PendingHostCommand){self.add(false,c)}
        pub(in crate) fn resolved(&mut self,c:HostCommand){self.add(true,c)}
        pub(in crate) fn resolve(&mut self)->Vec<PendingHostCommand>{
            let n=self.0.resolve(0).unwrap();
            self.batch(false,n)
        }
        pub(in crate) fn bind(&mut self,a:Acknowledgement){
            self.0.bind(0,a.session,a.generation,a.revision).unwrap();
        }
        pub(in crate) fn drain(&mut self,a:Option<Acknowledgement>,refused:bool)->Vec<HostCommand>{
            let (s,g,r)=a.map_or((0,0,0),|a|(a.session,a.generation,a.revision));
            let n=self.0.drain(0,a.is_none(),refused,s,g,r).unwrap();
            self.batch(true,n)
        }
    }
}

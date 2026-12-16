mod packet { include!(env!("ANDROID_PACKET")); }

// A handle per K arena, never a Rust copy of the payload. Only fields larger
// than a binding slice, or an exhausted arena, require another segment.
struct Packet(std::collections::VecDeque<packet::host::Session>);
// SAFETY: owned numeric rows and bytes only. Sending consumes the Packet.
// There is no shared access, host reference, callback or thread-local state.
unsafe impl Send for Packet {}
impl Packet {
    fn single(field:&[u8])->Self {Self::pack([field])}
    fn pack<'a>(fields:impl IntoIterator<Item=&'a [u8]>)->Self {
        let mut owners=std::collections::VecDeque::new();
        let mut current=Self::segment();
        for mut field in fields {
            loop {
                let (src,rest)=field.split_at(field.len().min(i32::MAX as usize));
                if !current.append(0,src,!rest.is_empty()).unwrap(){
                    owners.push_back(current);
                    current=Self::segment();
                    assert!(current.append(0,src,!rest.is_empty()).unwrap());
                }
                if rest.is_empty(){break}
                field=rest;
            }
        }
        owners.push_back(current);
        Self(owners)
    }
    fn segment()->packet::host::Session{
        let mut s=packet::host::Session::new(1).unwrap();
        s.create(0).unwrap();
        s
    }
    fn bytes(mut self)->Vec<u8>{self.next().unwrap()}
    fn text(self)->String{String::from_utf8(self.bytes()).unwrap()}
}
impl Iterator for Packet {
    type Item=Vec<u8>;
    fn next(&mut self)->Option<Vec<u8>>{
        let mut field=Vec::new();
        loop {
            let s=self.0.front_mut()?;
            if !s.pending(0).unwrap(){self.0.pop_front(); continue}
            let start=field.len();
            field.resize(start+s.length(0).unwrap() as usize,0);
            let more=s.more(0).unwrap();
            assert!(s.receive(0,&mut field[start..]).unwrap());
            if !more{return Some(field)}
        }
    }
}

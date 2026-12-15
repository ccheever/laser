// Reference implementation of a byte-oriented adapter over the public API.
// The overlay replaces the entire module with the K bridge.
mod backend {
    use exact_engine_api::{*,reply_authority::{ReplyStamp,ReplyEpoch}};
    use exact_image_api::ImageSize;
    fn typed<T:serde::de::DeserializeOwned+serde::Serialize>(s:&[u8])->Option<Vec<u8>> {
        serde_json::from_slice::<T>(s).ok().map(|v|serde_json::to_vec(&v).unwrap())
    }
    pub fn normalize(kind:usize,s:&[u8])->Option<Vec<u8>> {
        match kind {
            0=>typed::<Arrival>(s),
            1=>typed::<ReplyStamp>(s),
            2=>typed::<ImageSize>(s),
            3=>typed::<DrawBox>(s),
            4=>typed::<DrawList>(s),
            5=>typed::<DrawFailure>(s),
            _=>unreachable!()
        }
    }
    pub fn location(url:&str)->String { location_of(url).into() }

    pub fn authority()->(u64,u32,u32,bool,u64,bool) {
        use std::hash::{Hasher,DefaultHasher};
        let mut epoch=ReplyEpoch::default();
        let (info,stamp)=epoch.issue_for_owner(7,8,9);
        let serial=serde_json::from_value(serde_json::to_value(stamp).unwrap()).unwrap();
        let c=epoch.construction(7);
        let wrong=epoch.check_construction(8,&c,|_|true).unwrap_err();
        let refused=epoch.admit_durable(7,&info,&stamp,|_|Some((9,Verdict::Accepted)));
        let mut session=DrawSession::new(7);
        let a=session.advance();
        let b=session.advance();
        let mut hasher=DefaultHasher::new();
        hasher.write_u64(0);
        let generation=(hasher.finish()&0xfffffffffffff)|0x10000000000000;
        (serial,wrong as u32,refused as u32,a.stamp()!=b.stamp(),generation,
            ((1<<52)..(1<<53)).contains(&info.generation))
    }
}

fn main(){
    for (kind,s) in [
        (0,r#"{"ingress_ms":1e-45,"observed_ms":7}"#),(0,"1 2"),
        (1,"18446744073709551615"),(1,"0"),
        (2,r#"[1,2,3,4,"Δ",1.5,2]"#),(2,"[]"),
        (3,r#"{"x":1,"y":2,"width":3,"height":4,"u":[[1e309]]}"#),(3,"null"),
        (4,"[[[1,2],[],[255]],true]"),(4,"[[[256]],false]"),
        (5,r#"{"Drawer":"bad\nkey"}"#),(5,r#""Full""#),(5,"{}")
    ] {
        println!("{kind} {:?}",backend::normalize(kind,s.as_bytes()));
    }
    println!("{:?}",backend::authority());
    println!("{}",backend::location("https://example.org/a/../b?q=1#section"));
}

include!(concat!(env!("LANE_ROOT"), "/scratch/native/grants.rs"));
use exact_grants as reference;
fn main() {
    let mut seed = 0x36451u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    let alphabet = b"aBd9---._!?";
    for i in 0..4096 {
        let mut s = String::from("_");
        for _ in 0..(i%19) {
            s.push(alphabet[next() as usize % alphabet.len()] as char);
        }
        s.push_str(["._tcp","._udp","._TCP",""][i%4]);
        assert_eq!(ffi::gr_is_service_type(s.as_bytes()).unwrap(), reference::is_service_type(&s), "{s}");
    }
    println!("4096 service types matched");
    for i in 0..4096 {
        let addr=std::net::Ipv4Addr::from(next());
        let host=match i%6 {
            0=>format!("[::ffff:{addr}]"),
            1=>format!("[fd00:{:x}::1]",next()&65535),
            2=>format!("{}.{}.LOCAL.",next(),next()),
            3=>format!("[{:x}::{}]",next()&65535,addr),
            4=>format!("10.0.{}.{}",next()%300,next()%300),
            _=>addr.to_string()
        };
        for dev in [true,false] {
            assert_eq!(ffi::gr_is_local_network(host.as_bytes(),dev).unwrap(),reference::is_local_network(&host,dev),"{host}");
        }
        assert_eq!(ffi::gr_is_cloud_metadata(host.as_bytes()).unwrap(),reference::is_cloud_metadata(&host));
    }
    println!("4096 hosts matched");
    let mut data=Vec::new();
    for _ in 0..1025 {
        let mut digest=[0;32];
        let mut hex=[0;64];
        assert!(ffi::gr_sha256(&data,&mut digest).unwrap());
        assert_eq!(digest,reference::sha256::sha256(&data));
        assert!(ffi::gr_hex_digest(&digest,&mut hex).unwrap());
        assert_eq!(hex.as_slice(),reference::sha256::hex_digest(&digest).as_bytes());
        data.push(next() as u8);
    }
    println!("1025 digests and encodings matched");
}

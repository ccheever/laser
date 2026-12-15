#[allow(unused_imports)]
mod k { include!("abi/mac.rs"); }

fn bytes(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i|u8::from_str_radix(&s[i..i+2],16).unwrap()).collect()
}

fn main() {
    let cases = std::fs::read_to_string("links.tsv").unwrap();
    assert_eq!(cases.lines().count(),514);
    for row in cases.lines() {
        let v: Vec<_> = row.split('\t').collect();
        let bits=bytes(v[1]);
        let weights=bytes(v[2]).chunks_exact(4).map(|w|u32::from_le_bytes(w.try_into().unwrap())).collect::<Vec<_>>();
        let names=bytes(v[3]);
        let sources=bytes(v[4]);
        let mut buf=vec![0;v[6].parse().unwrap()];
        let n=k::mac_links(v[0]=="true", &bits, &weights, &names,&sources,false,v[5]=="true",&mut buf).unwrap();
        assert_eq!(n,buf.len() as u64);
        let digest=buf.iter().fold(0xcbf29ce484222325u64, |v,b| (v ^ u64::from(*b)).wrapping_mul(0x100000001b3));
        assert_eq!(digest,v[7].parse::<u64>().unwrap());
    }
    assert_eq!(k::mac_links(false,&[],&[],&[],&[],false,false,&mut []).unwrap(),u64::MAX);
}

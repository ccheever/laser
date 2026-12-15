use exact_engine_api::{Verdict,ea_k};
use exact_image_api::{ImageObservations, ImageSize};
fn hex(data:&[u8])->String {data.iter().map(|b|format!("{b:02x}")).collect()}

struct Images { header:[u64;4], live:[u64;6], source:Vec<u8> }
impl ImageObservations for Images {
    fn image_sizes(&mut self,sizes:&[ImageSize])->Verdict {
        let mut bytes=self.source.clone();
        let mut reports=vec![];
        for v in sizes {
            let range=bytes.len() as u64 | (v.source.len() as u64)<<32;
            bytes.extend_from_slice(v.source.as_bytes());
            reports.extend([v.session,v.revision,v.node.into(),v.generation.into(),range,
                v.width.to_bits() as u64 | (v.height.to_bits() as u64)<<32]);
        }
        let [scope,requested,session,revision]=self.header;
        match ea_k::ea_image_request(scope,requested,session,revision,&reports,&mut self.live,&bytes).unwrap() {
            0=>Verdict::Accepted,2=>Verdict::Idle,4=>Verdict::Dropped,5=>Verdict::WrongSession,
            6=>Verdict::StaleGeneration,16=>Verdict::AppRefused,_=>unreachable!()
        }
    }
}

fn main() {
    use std::io::BufRead;
    image_reads();
    #[cfg(exact_canvas_draw)] draw_wires();
    for line in std::io::stdin().lock().lines() {
        let line=line.unwrap();
        let (words,hex_bytes)=line.split_once(" x").unwrap();
        let v:Vec<u64>=words.split_whitespace().skip(1).map(|w|w.parse().unwrap()).collect();
        let bytes:Vec<u8>=(0..hex_bytes.len()).step_by(2).map(|i|u8::from_str_radix(&hex_bytes[i..i+2],16).unwrap()).collect();
        let (src,report)=bytes.split_at(v[7] as usize);
        let mut images=Images{header:v[..4].try_into().unwrap(),live:[v[2],v[3],v[10],v[4],v[7]<<32,v[5]|v[6]<<32],source:src.to_vec()};
        let size=ImageSize{session:v[8],revision:v[9],node:v[10] as u32,generation:v[11] as u32,
             source:String::from_utf8(report.to_vec()).unwrap(),width:f32::from_bits(v[12] as u32),height:f32::from_bits(v[13] as u32)};
        let json=serde_json::to_vec(&size).unwrap();
        let mut wire=vec![0;512];
        let n=ea_k::ea_encode_image(&[v[8],v[9],v[10],v[11],(report.len() as u64)<<32,v[12]|v[13]<<32],report,&mut wire).unwrap();
        assert_eq!(json,wire[..n as usize]);
        let before=images.live[5];
        let verdict=images.image_sizes(&vec![size;v[14] as usize]);
        assert_eq!(verdict as u64,v[15]);
        assert_eq!(images.live[5],if verdict==Verdict::Accepted {v[12]|v[13]<<32} else {before});
    }
}

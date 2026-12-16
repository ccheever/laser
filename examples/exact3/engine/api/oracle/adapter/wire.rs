use exact_engine_api::{Verdict,ea_k};
use exact_image_api::{ImageObservations, ImageSize};
fn hex(data:&[u8])->String {data.iter().map(|b|format!("{b:02x}")).collect()}

struct Images { header:[u64;4], live:[u64;6], source:Vec<u8> }
impl ImageObservations for Images {
    fn image_sizes(&mut self,sizes:&[ImageSize])->Verdict {
        let mut bytes=self.source.clone();
        let mut reports=vec![];
        for v in sizes {
            let Ok(start)=u32::try_from(bytes.len()) else {return Verdict::AppRefused};
            let Ok(length)=u32::try_from(v.source.len()) else {return Verdict::AppRefused};
            if start.checked_add(length).is_none(){return Verdict::AppRefused}
            let range=u64::from(start) | u64::from(length)<<32;
            bytes.extend_from_slice(v.source.as_bytes());
            reports.extend([v.session,v.revision,v.node.into(),v.generation.into(),range,
                v.width.to_bits() as u64 | (v.height.to_bits() as u64)<<32]);
        }
        let [scope,requested,session,revision]=self.header;
        let mut local=self.live;
        let result=ea_k::ea_image_request(scope,requested,session,revision,&reports,&mut self.live,&bytes,&mut []).unwrap();
        // Matching scopes have the same stock fixture answer at the local door.
        if requested==scope {
            let direct=ea_k::ea_image_sizes(session,revision,false,&reports,&mut local,&bytes,&[],&mut [0;4]).unwrap();
            assert_eq!((direct,local),(result,self.live));
        }
        match result {
            0=>Verdict::Accepted,2=>Verdict::Idle,4=>Verdict::Dropped,5=>Verdict::WrongSession,
            6=>Verdict::StaleGeneration,16=>Verdict::AppRefused,_=>unreachable!()
        }
    }
}

fn main() {
    use std::io::BufRead;
    if std::env::var_os("EA_DRAW_ONLY").is_some(){
        #[cfg(exact_canvas_draw)] draw_wires();
        return
    }
    image_reads();
    if std::env::var_os("EA_IMAGE_ONLY").is_some(){return}
    #[cfg(exact_canvas_draw)] draw_wires();
    for line in std::io::stdin().lock().lines() {
        let line=line.unwrap();
        let (words,hex_bytes)=line.split_once(" x").unwrap();
        let v:Vec<u64>=words.split_whitespace().skip(1).map(|w|w.parse().unwrap()).collect();
        let bytes:Vec<u8>=(0..hex_bytes.len()).step_by(2).map(|i|u8::from_str_radix(&hex_bytes[i..i+2],16).unwrap()).collect();
        let (src,report)=bytes.split_at(usize::try_from(v[7]).unwrap());
        let mut images=Images{header:v[..4].try_into().unwrap(),live:[v[2],v[3],v[10],v[4],v[7]<<32,v[5]|v[6]<<32],source:src.to_vec()};
        let size=ImageSize{session:v[8],revision:v[9],node:v[10].try_into().unwrap(),generation:v[11].try_into().unwrap(),
             source:String::from_utf8(report.to_vec()).unwrap(),width:f32::from_bits(v[12].try_into().unwrap()),height:f32::from_bits(v[13].try_into().unwrap())};
        let json=serde_json::to_vec(&size).unwrap();
        let mut wire=vec![0;json.len()];
        let n=ea_k::ea_encode_image(&[v[8],v[9],v[10],v[11],u64::from(u32::try_from(report.len()).unwrap())<<32,v[12]|v[13]<<32],report,&mut wire).unwrap();
        assert_eq!(json,wire[..usize::try_from(n).unwrap()]);
        let before=images.live[5];
        let verdict=images.image_sizes(&vec![size;usize::try_from(v[14]).unwrap()]);
        assert_eq!(verdict as u64,v[15]);
        assert_eq!(images.live[5],if verdict==Verdict::Accepted {v[12]|v[13]<<32} else {before});
    }
}

use std::path::Path;
use serde_json::Value;
#[allow(dead_code)]
mod k { include!(env!("IOS_ABI")); }

fn next(seed: &mut u64) -> u64 {
    *seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *seed>>16
}
fn encode(input:&[u8],first:bool, expected:Result<String,String>) {
    let mut tape=vec![0;input.len()];
    let mut dst=vec![0;64];
    let mut message=[0;128];
    let at=if first{0}else{3};
    loop {
        let n=k::ios_lease_json(input,at,false,&mut tape,&mut dst,&mut message)
            .unwrap_or_else(|e|panic!("{e:?} on {input:?}"));
        if n == -1 {
            assert!(dst.len()<input.len()*8+1024,"no progress {input:?}");
            dst.resize(dst.len()*2,0);
            continue;
        }
        let actual=if n<0 {
            Err(String::from_utf8(message[..(-n-2) as usize].to_vec()).unwrap())
        }else{
            assert_eq!(dst[at as usize],if first{b'['}else{b','});
            Ok(String::from_utf8(dst[at as usize+1..n as usize].to_vec()).unwrap())
        };
        assert_eq!(actual,expected,"lease input {input:?}");
        break
    }
}
fn main(){
    let mut seed=0x3172u64;
    let mut cases=0;
    let mut paths=0;
    let mut invalid=0;
    let mut data=Vec::new();
    let tags:&[&[u8]]=&[b"null",b"25",b"-0",b"false",b"true",b"0.125",b"{}",b"[]",
        br#""\ud83d\ude0a""#,br#""\uDC00""#,br#""\u+000""#,br#""\t\n""#,
        b"1e309",b"18446744073709551616",b"1.0",b"\n",b"\xff",b"\x01",b"\"\x00\""];
    let names=["/","/a/","/b/","abc","/.","/..","/data/Containers/Data/Application/",
        "/abc/data/Containers/Data/Application/","/../","/x/y/","/\u{2603}/","/abc/"];
    for i in 0..1_000_000 {
        let v=next(&mut seed);
        data.clear();
        let tag=tags[(next(&mut seed) as usize)%tags.len()];
        match i%12 {
            0=>data.extend_from_slice(format!("{{\"pid\":{v},\"device\":null}}").as_bytes()),
            1=>{data.extend_from_slice(b"{\"a\":1,\"\\u0061\":");data.extend_from_slice(tag);data.push(b'}');}
            2=>{data.extend_from_slice(b"[\n");data.extend_from_slice(tag);data.extend_from_slice(b",true]");}
            3=>data.extend_from_slice(format!("\"{v}\\n\\t\"").as_bytes()),
            4=>data.extend_from_slice(&[b'"',v as u8,b'"']),
            5=>data.extend_from_slice(&[v as u8]),
            6=>data.extend_from_slice(format!("{{\"z\":{v},\"a\":{{}}}}").as_bytes()),
            7=>data.extend_from_slice(tag),
            8=>{data.extend_from_slice(b"{\n\"x\":");data.push(v as u8);data.push(b'}');}
            9=>data.extend_from_slice(format!("{}e-{}",v%100000, v%28).as_bytes()),
            10=>{
                let depth=if i<1000 {126+(v as usize)%4} else {(v as usize)%6};
                data.resize(depth,b'[');
                data.extend_from_slice(tag);
                data.extend(std::iter::repeat_n(b']',depth));
            }
            _=>{
                data.extend_from_slice(b"{\"x\":[false,null]}");
                let index=(v as usize)%data.len();
                data[index]=(v>>8) as u8;
            }
        }
        let expected=serde_json::from_slice::<Value>(&data)
            .map(|v|serde_json::to_string(&v).unwrap()).map_err(|e|e.to_string());
        invalid+=usize::from(expected.is_err());
        encode(&data,i%2==0,expected);
        cases+=1;
        let row=Row{id:names[(next(&mut seed) as usize)%names.len()].trim_matches('/').into()};
        let mut path=String::new();
        for _ in 0..v%6 {path.push_str(names[next(&mut seed) as usize%names.len()]);}
        let expected=Pool.container(&row,Path::new(&path)).is_ok();
        assert_eq!(k::ios_container(row.id.as_bytes(),path.as_bytes()).unwrap(),expected,
                   "id={:?} path={path:?}",row.id);
        paths+=1;
    }
    println!("{{\"json\":{cases},\"invalid_json\":{invalid},\"container\":{paths}}}");
}

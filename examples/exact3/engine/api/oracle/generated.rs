// Stock serde_json and Exact3 are the only sources of expected answers.
use exact_engine_api::{*,reply_authority::ReplyStamp};
use exact_image_api::ImageSize;
use exact_collection_door::{OriginRefusal,ReplaceRefusal};
use serde_json::{from_slice,to_vec};
mod k { include!(env!("BINDINGS")); }
const N:usize=1_000_000;
struct Seed(u64);
impl Seed {
    fn next(&mut self)->u64 {
        self.0=self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0>>8
    }
    fn pick<'a>(&mut self,values:&'a [&'a str])->&'a str{
        values[self.next() as usize%values.len()]
    }
    fn number(&mut self)->String {
        match self.next()%6 {
            0=>format!("{}e{}",self.next(),(self.next()%701) as i32-360),
            1=>format!("{}{}.{}e-{}",self.pick(&["","-"]),self.next(),self.next(),self.next()%330),
            2=>format!("{}",self.next()),
            _=>self.pick(&["0","-0","1.0","1e309","-1e40","1e-45","1e-324","7.0064923216240854e-46",
                "16777217.0000000001","16777217.000000001","4294967295","4294967296",
                "18446744073709551615","18446744073709551616","-9223372036854775808",
                "01","+1","3.","1e","null","1e-999999999999","1e999999999999"]).into()
        }
    }
    fn mutate(&mut self,json:String,i:usize)->Vec<u8>{
        let mut v=json.into_bytes();
        let pos=self.next() as usize%v.len();
        match self.next()%12 {
            0=>v[pos]=i as u8,
            1=>v.truncate(pos),
            2=>v.insert(pos,(self.next()%32) as u8),
            3=>v.push(255),
            4=>v[pos]=255,
            _=>{}
        }
        v
    }
}
fn encoded(n:i64,buf:&[u8],stock:Vec<u8>,s:&[u8]){
    assert!(n>=0,"wire refused {s:?} {n}");
    assert_eq!(&buf[..n as usize],stock,"wire for {s:?}");
}
mod depth;
fn main(){
    depth::check();
    let mut seed=Seed(0xadd1357);
    let mut accepted=[0usize;9];
    let mut wire=vec![0u8;131072];
    let words=[0x558f2d7e,0x5368d4a5,0x551184e7,0xd58f2d7e];
    let [x,y,width,height]=words.map(f32::from_bits);
    let expected=to_vec(&DrawBox{x,y,width,height}).unwrap();
    encoded(k::ea_box_wire(&words,&mut wire).unwrap(),&wire,expected,b"exponent 13");
    let mut data=vec![0u8;65536];
    let mut stack=vec![0u8;65536];
    let mut chars=0;
    for c in char::MIN..=char::MAX {
        let name=c.to_string();
        let want=ReplaceRefusal::Port(OriginRefusal::ProductLinks{name:name.clone().into()}).to_string();
        let n=k::ea_origin_detail(7,0,0,b"",name.as_bytes(),&mut wire).unwrap();
        encoded(n,&wire,want.into_bytes(),name.as_bytes());
        chars+=1;
    }
    println!("unicode {chars}");
    // A conflicting final report must not publish any of its predecessors.
    let dim=1f32.to_bits() as u64;
    let row=[1,1,7,3,1<<32,dim | dim<<32];
    let mut live=[1,1,7,3,1<<32,0];
    let unchanged=live;
    let mut batch=row.repeat(100_000);
    *batch.last_mut().unwrap()+=1;
    assert_eq!(k::ea_image_sizes(1,1,false,&batch,&mut live,b"a",&[],&mut []).unwrap(),Verdict::AppRefused as u32);
    assert_eq!(live,unchanged);
    *batch.last_mut().unwrap()-=1;
    assert_eq!(k::ea_image_sizes(1,1,false,&batch,&mut live,b"a",&[],&mut []).unwrap(),Verdict::Accepted as u32);
    assert_eq!(live,row);
    println!("batch {}",batch.len()/6);
    for i in 0..N {
        let num=seed.number();
        let other=seed.number();
        let id=if i%5==0 {other.clone()}else{(seed.next()%4294967296).to_string()};
        let text=seed.pick(&[r#""""#,r#""bücher""#,r#""\"\\\n\t""#,r#""\u0000""#,r#""\uD800""#,r#""\ud834\udd1e""#,r#""\uDC00""#,r#""a🍎""#,"null"]);
        let depth=if i<8 {[126,127,128,129,200,4096,8192,16000][i]}else{(seed.next()%8) as usize};
        let inner=seed.pick(&[r#""\uD800""#,"1e309","true","null",r#"{"nested":false}"#,"0","false"]);
        let extra=format!("{}{}{}", "[".repeat(depth),inner,"]".repeat(depth));
        let key=seed.pick(&["unknown","u","extra","long_unknown_field_name_99","ignored","ignored","width"]);
        let scalar=if i<635 {format!("1e{}",i as i32-325)}else{num.clone()};
        let a=match i%5 {
            _ if i<635=>scalar.into_bytes(),
            0=>seed.mutate(format!(r#"{{"ingress_ms":{num},"observed_ms":{other},"u":{extra}}}"#),i),
            1=>seed.mutate(format!(r#"{{"observed_ms":{num}, "ingress_ms":{id}}}"#),i),
            _=>seed.mutate(format!("\r\n{scalar} "),i)
        };
        let mut times=[0;2];
        let rust=from_slice::<Arrival>(&a).ok().map(|x|[!x.ms().to_bits(),x.observed_ms().map_or(0,|v|!v.to_bits())]);
        assert_eq!(k::ea_arrival_read(&a,&mut times).unwrap().then_some(times),rust,"arrival {i} {a:?}");
        if rust.is_some() {
            let v=from_slice::<Arrival>(&a).unwrap();
            encoded(k::ea_arrival_write(times[0],times[1],&mut wire).unwrap(),&wire,to_vec(&v).unwrap(),&a);
            accepted[0]+=1;
        }
        let s=seed.mutate(format!(" {other}\t"),i);
        let stamp=from_slice::<ReplyStamp>(&s).ok();
        let got=k::ea_stamp_read(&s).unwrap();
        assert_eq!(got!=0,stamp.is_some(),"stamp {i} {s:?}");
        if let Some(v)=stamp {
            encoded(k::ea_stamp_write(got,&mut wire).unwrap(),&wire,to_vec(&v).unwrap(),&s);
            accepted[1]+=1;
        }
        let b=if i%4==3 { format!("[{num},{other},1,-0.0]") }
            else {format!(r#"{{"x":{num}, "height":-0.0,"{key}":{extra},"width":1,"y":{id}}}"#)};
        let b=if i<8 {format!(r#"{{"x":1,"y":2,"width":3,"height":4,"u":{extra}}}"#).into_bytes()}else{seed.mutate(b,i)};
        let mut words=[0;4];
        let stock=from_slice::<DrawBox>(&b).ok();
        let ok=k::ea_box_read(&b,&mut words,&mut stack).unwrap();
        assert_eq!(ok,stock.is_some(),"box {i} {b:?}");
        if let Some(v)=stock {
            assert_eq!(words,[v.x,v.y,v.width,v.height].map(f32::to_bits),"box {i} {b:?}");
            encoded(k::ea_box_wire(&words,&mut wire).unwrap(),&wire,to_vec(&v).unwrap(),&b);
            accepted[2]+=1;
        }
        let image=if i%4==3 {format!("[0,1,{id},0,{text},{num},0]")}
            else {format!(r#"{{"height":{num},"width":-3.5,"source":{text},"{key}":{extra},"generation":0,"node":{id},"revision":1,"session":0}}"#)};
        let img=if i<8 {format!(r#"{{"height":1,"width":1,"source":"x","u":{extra},"generation":0,"node":7,"revision":1,"session":0}}"#).into_bytes()}else{seed.mutate(image,i)};
        let mut row=[0;6];
        let stock=from_slice::<ImageSize>(&img).ok();
        let n=k::ea_decode_image(&img,&mut row,&mut data,&mut stack).unwrap();
        assert_eq!(n>=0,stock.is_some(),"image {i} {img:?}");
        if let Some(v)=stock {
            assert_eq!(row,[v.session,v.revision,v.node.into(),v.generation.into(),(v.source.len() as u64)<<32,
                v.width.to_bits() as u64 | (v.height.to_bits() as u64)<<32],"image {i} {img:?}");
            assert_eq!(&data[..n as usize],v.source.as_bytes(),"image {i} {img:?}");
            encoded(k::ea_encode_image(&row,&data[..n as usize],&mut wire).unwrap(),&wire,to_vec(&v).unwrap(),&img);
            accepted[3]+=1;
        }
        let rows=match i%5 {
            0=>"[]".into(),1=>format!("[[{num}]]"),2=>"[[],[0,255],[]]".into(),
            _=>format!("[[{},{}],[{}]]",i%257,seed.next()%258,seed.next()%256)
        };
        let flag=seed.pick(&["false","true","0","true"]);
        let lists=if i%3==0 {format!("[{rows},{flag}]")}else{format!(r#"{{"lists":{rows},"u":{extra},"wants_frame":{flag}}}"#)};
        let list=seed.mutate(lists,i);
        let stock=from_slice::<DrawList>(&list).ok();
        let mut ends=[0;32];
        let n=k::ea_list_read(&list,&mut ends,&mut data,&mut stack).unwrap();
        assert_eq!(n>=0,stock.is_some(),"list {i} {list:?}");
        if let Some(v)=stock {
            assert_eq!(n,v.lists.len() as i64*2+i64::from(v.wants_frame));
            let mut from=0;
            for (j,l) in v.lists.iter().enumerate() {
                assert_eq!(&data[from..ends[j] as usize],l,"list {i} {list:?}");
                from=ends[j] as usize;
            }
            encoded(k::ea_list_wire(&ends[..v.lists.len()],&data[..from],v.wants_frame,&mut wire).unwrap(),&wire,to_vec(&v).unwrap(),&list);
            accepted[4]+=1;
        }
        let tag=seed.pick(&["Full","UnknownSurface","Drawer","Unavailable","Other"]);
        let failure=match i%4 {
            0=>format!(r#""{tag}""#),1=>format!(r#"{{"{tag}":null}}"#),
            _=>format!(r#"{{"{tag}":{text}}}"#)
        };
        let f=seed.mutate(failure,i);
        let stock=from_slice::<DrawFailure>(&f).ok();
        let n=k::ea_failure_read(&f,&mut data).unwrap();
        assert_eq!(n>=0,stock.is_some(),"failure {i} {f:?}");
        if let Some(v)=stock {
            encoded(k::ea_failure_wire((n%4) as u32,&data[..(n/4) as usize],&mut wire).unwrap(),&wire,to_vec(&v).unwrap(),&f);
            accepted[5]+=1;
        }
        let offset=if i%19==0 {u32::MAX}else{(seed.next()%(img.len() as u64+1)) as u32};
        let count=if i%17==0 {u32::MAX}else{(seed.next()%(img.len() as u64+1)) as u32};
        let o=Observation{value_offset:offset,value_count:count,..Default::default()};
        let want=observation_text(o,&img).map_or_else(|e|e as u32,|_|0);
        assert_eq!(k::ea_observation_text(&img,offset,count).unwrap(),want,"observation {i} {offset} {count} {img:?}");
        accepted[6]+=usize::from(want==0);
        let scheme=seed.pick(&["https://example.org/","http://localhost/","/","","app:"]);
        let part=seed.pick(&["",".","..","a b","%2e","💫","%ff","á"]);
        let url=format!("{scheme}{part}/{id}?v={part}#{}",i%701);
        let mut arena=[0;2048];
        let n=k::ea_location_of(url.as_bytes(),&mut arena,&mut data).unwrap();
        assert!(n>=0,"location {url}");
        assert_eq!(&data[..n as usize],location_of(&url).as_bytes(),"location {url}");
        accepted[7]+=1;
        assert_eq!(k::ea_collection_id(url.as_bytes(),part.as_bytes()).unwrap(),i64::from(exact_collection_door::collection_id(&url,part).unwrap()),"collection {url} {part}");
        accepted[8]+=1;
    }
    for (name,n) in ["arrival","stamp","box","image","list","failure","observation","location","collection"].into_iter().zip(accepted){
        assert!(n>0);
        println!("generated {name} {N} accepted {n}");
    }
}

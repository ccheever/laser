use exact_plan::{collection::*, FieldsId, PlanError};

fn put(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend((bytes.len() as u32).to_le_bytes());
    out.extend(bytes);
}

fn decl(name: &[u8], authority: u8, order: &[u8], pitch: u64) -> Vec<u8> {
    let mut d=vec![1];
    put(&mut d,name);
    d.extend(1u32.to_le_bytes());
    d.extend(5u32.to_le_bytes());
    d.extend([authority,order.len() as u8]);
    d.extend(order);
    d.extend(3u32.to_le_bytes());
    d.extend(pitch.to_le_bytes());
    d.extend([0;20]);
    d
}

// A distinctive body version lets the stock decoder distinguish
// advancement past framing from a rejection in an earlier field.
const STOP: u32=0x9feaba71;

fn frame(digest: u64, d: &[u8]) -> Vec<u8> {
    let mut bytes=MAGIC.to_vec();
    bytes.extend(digest.to_le_bytes());
    put(&mut bytes,d);
    let mut body=exact_plan::MAGIC.to_vec();
    body.extend(STOP.to_le_bytes());
    put(&mut bytes,&body);
    bytes
}

fn observe(out: &mut Vec<u8>, bytes: &[u8], reader: u8, purpose: u8) {
    let a=[Admission::Open, Admission::NoPort, Admission::InPlace][purpose as usize];
    let error=match reader {
        0=>CollectionPlan::decode_flat(bytes,a),
        1=>CollectionPlan::decode(bytes,a),
        2=>CollectionPlan::decode_served_extended(bytes,a),
        _=>CollectionPlan::decode_extended(bytes,a),
    }.unwrap_err();
    let mut inner=None;
    let (tag,name,reason)=match error {
        Error::Format(PlanError::UnsupportedVersion(STOP))=>(0,String::new(),0),
        Error::Format(e)=> {inner=Some(e);(1,String::new(),0)}
        Error::ProductLinks{name}=>(3,name,0),
        Error::Collection{name,reason}=> {
            use Refusal::*;
            let id=match reason {
                Count=>1,Name=>2,Authority=>3,Order=>4,Pitch=>5,TooLarge=>15,
                NoPort=>16,ReplaceWhole=>17,Declaration(e)=>{inner=Some(e);23},Source=>24,
                _=>panic!("{reason:?}"),
            };
            (2,name,id)
        }
    };
    let (kind,x,y)=match inner {
        None=>(0,0,0),
        Some(PlanError::Truncated{needed,available})=>(1,needed as u64,available as u64),
        Some(PlanError::BadMagic)=>(2,0,0),
        Some(PlanError::FormatDigestMismatch{expected,actual})=>(7,expected,actual),
        Some(PlanError::BadCount(n))=>(10,n as u64,0),
        Some(PlanError::BadUtf8)=>(11,0,0),
        Some(PlanError::TrailingBytes(n))=>(12,n as u64,0),
        Some(PlanError::UnknownEnum{table:"collection_sites",field:"operation",value})=>(13,value as u64,0),
        e=>panic!("{e:?}"),
    };
    out.extend([reader,purpose]);
    put(out,bytes);
    out.extend([tag,reason,kind]);
    out.extend(x.to_le_bytes());
    out.extend(y.to_le_bytes());
    put(out,name.as_bytes());
}

fn main() {
    let mut out=Vec::new();
    let mut count=0u32;
    let mut save=|bytes: &[u8], reader: u8, purpose: u8| {
        observe(&mut out,bytes,reader,purpose);
        count+=1;
    };
    let good=1.5f64.to_bits();
    let base=decl(b"notes",ORIGIN,&[KEY_ASCENDING],good);
    let plain=frame(DIGEST,&base);
    for count in [0u8,2,255] {
        let mut changed=base.clone();
        changed[0]=count;
        save(&frame(DIGEST,&changed),3,0);
    }
    for n in 0..plain.len() { save(&plain[..n],3,0); }
    for n in 0..base.len() { save(&frame(DIGEST,&base[..n]),3,0); }
    for i in 0..plain.len()-8 {
        let mut bad=plain.clone();
        bad[i]^=0xff;
        save(&bad,3,0);
    }
    let mut mapped=decl(b"rows",SERVED,&[SERVED_ORDER],good);
    mapped.extend(9u32.to_le_bytes());
    mapped.extend(u32::MAX.to_le_bytes());
    mapped.extend(2u32.to_le_bytes());
    put(&mut mapped,b"");
    put(&mut mapped,b"/key");
    for n in 0..mapped.len() { save(&frame(SERVED_EXTENDED_DIGEST,&mapped[..n]),3,0); }
    let mut served=decl(b"rows",SERVED,&[KEY_ASCENDING],good);
    served.extend(9u32.to_le_bytes());
    let mut composite=served.clone();
    composite.extend(4u32.to_le_bytes());
    composite.extend(0u32.to_le_bytes());
    let projected=decl(b"key",ORIGIN,&encode_origin_order(FieldsId(5),FieldsId(17),true),good);
    for reader in 0..4 {
        for purpose in 0..3 {
            for (digest,d) in [(DIGEST,&base),(ORIGIN_ORDER_DIGEST,&projected),
                (SERVED_DIGEST,&served),(SERVED_EXTENDED_DIGEST,&mapped),
                (SERVED_EXTENDED_DIGEST,&composite)] {
                save(&frame(digest,d),reader,purpose);
            }
        }
        for digest in [DIGEST,ORIGIN_ORDER_DIGEST,SERVED_DIGEST,SERVED_EXTENDED_DIGEST,0] {
            for d in [&base,&projected,&served,&mapped] {
                save(&frame(digest,d),reader,0);
            }
        }
    }
    for pitch in [0,1,1u64<<63,f64::INFINITY.to_bits(),f64::NAN.to_bits(),f64::MAX.to_bits(),(-1f64).to_bits()] {
        save(&frame(DIGEST,&decl(b"pitch",ORIGIN,&[KEY_ASCENDING],pitch)),3,0);
    }
    for order in [vec![],vec![0],vec![1],vec![5,0,0,0,0],vec![5,0,0,0,1],vec![1,0,0,0,2],vec![1,0,0,0,1,0],vec![255;4]] {
        save(&frame(ORIGIN_ORDER_DIGEST,&decl(b"ord",ORIGIN,&order,good)),1,0);
    }
    let mut invalid=mapped.clone();
    invalid.truncate(invalid.len()-8);
    put(&mut invalid,b"");
    save(&frame(SERVED_EXTENDED_DIGEST,&invalid),3,0);
    for second in [7u32,u32::MAX] {
        let mut both=served.clone();
        both.extend(second.to_le_bytes());
        both.extend(0u32.to_le_bytes());
        save(&frame(SERVED_EXTENDED_DIGEST,&both),3,0);
    }
    for op in [0,1,2,3,4,255] {
        let mut write=base[..base.len()-8].to_vec();
        write.extend(1u32.to_le_bytes());
        write.extend([0;8]);
        write.push(op);
        write.extend([0;16]);
        write.extend(1u32.to_le_bytes());
        put(&mut write,b"entity");
        save(&frame(DIGEST,&write),3,0);
    }
    for name in [&b""[..],b"\xff",b"x\0y"] {
        save(&frame(DIGEST,&decl(name,ORIGIN,&[0],good)),3,0);
    }
    let mut trailing=plain.clone();
    trailing.push(0);
    save(&trailing,3,0);
    for (key,field,desc) in [(5u32,5,false),(5,5,true),(5,6,false),(5,u32::MAX,true)] {
        out.extend(key.to_le_bytes());
        out.extend(field.to_le_bytes());
        out.push(desc as u8);
        put(&mut out,&encode_origin_order(FieldsId(key),FieldsId(field),desc));
    }
    let mut trace=count.to_le_bytes().to_vec();
    trace.extend(out);
    std::fs::write("frame.bin",trace).unwrap();
}

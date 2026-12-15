fn atom_rows() {
    macro_rules! samples {
        ($kind:literal,$ty:ty,$($s:literal),+)=>{$({
            let mut w=exact_game_data::Writer::new();
            w.u32($kind);
            w.str($s);
            match $s.parse::<$ty>(){
                Ok(value)=>{
                    let text=value.to_string();
                    if text=="NaN" && $kind==9 {w.bytes(&0x7fc00000u32.to_le_bytes());}
                    else if text=="NaN" && $kind==10 {w.bytes(&0x7ff8000000000000u64.to_le_bytes());}
                    else {w.bytes(&exact_game_data::encode(&value));}
                    w.raw(text.as_bytes());
                }
                Err(_)=>w.len(0)
            }
            vector("atom",w.as_bytes());
        })+}
    }
    samples!(0, bool, "true", "false", "True");
    samples!(1, u8, "255", "256", "-1", "0");
    samples!(2, u16, "+65535", "65536");
    samples!(3, u32, "0", "4294967295", "4294967296");
    samples!(4, u64, "18446744073709551615", "18446744073709551616");
    samples!(5, i8, "-128", "127", "128", "-129");
    samples!(6, i16, "-32768", "32768");
    samples!(7, i32, "-2147483648", "2147483647", "2147483648");
    samples!(8, i64, "-9223372036854775808", "-9223372036854775809");
    samples!(9, f32, "0.1", "1.25", "-9.75", "-0", "1e-42", "inf", "NaN", "-NaN", "0", "1.1.1");
    samples!(
        10,
        f64,
        "1e-230",
        "-0.1",
        "0.0000001234",
        "NaN",
        "-NaN", "0", "-0",
        "-inf",
        "12b"
    );
    use exact_game_data::{Data, Shape, Writer};
    for value in [
        vec![Some([1u16, 2]), None, Some([7, 8])],
        vec![],
        vec![None],
    ] {
        let mut shape = Writer::new();
        Vec::<Option<[u16; 2]>>::shape().encode(&mut shape);
        let mut w = Writer::new();
        w.bytes(shape.as_bytes());
        w.raw(&exact_game_data::encode(&value));
        vector("walk", w.as_bytes());
    }
    let mut shape = Writer::new();
    exact_game_core::InputEvent::shape().encode(&mut shape);
    for f in cases::valid().records().iter().flat_map(|r| &r.frames) {
        for e in f.events() {
            let mut w = Writer::new();
            w.bytes(shape.as_bytes());
            w.raw(&exact_game_data::encode(e));
            vector("walk", w.as_bytes());
        }
    }
}
fn variants(c: &Capsule) {
    use exact_game_data::{Reader, Shape};
    let data = &c.header().input_shapes;
    let printed = data[0] == 128;
    let mut r = Reader::new(data);
    if printed {
        r.u8().unwrap();
    }
    Shape::decode(&mut r).unwrap();
    while !r.is_empty() {
        r.u64().unwrap();
        for _ in 0..r.count().unwrap() {
            let start = r.position();
            r.u32().unwrap();
            if printed {
                r.u64().unwrap();
            }
            r.str().unwrap();
            let mut v = vec![data[0]];
            v.extend(&data[start..r.position()]);
            vector("variant", &v);
        }
    }
}

fn directories(c: &Capsule) {
    use exact_game_data::{Reader, Shape, Writer, shared_sort_by};
    let data = &c.header().input_shapes;
    let mut r = Reader::new(data);
    let printed = data[0] == 128;
    if printed { r.u8().unwrap(); }
    let mut wire=Writer::new();
    Shape::decode(&mut r).unwrap().encode(&mut wire);
    let mut ids=Vec::new();
    let mut keys=Vec::new();
    while !r.is_empty() {
        let id = r.u64().unwrap();
        ids.push(id);
        for _ in 0..r.count().unwrap() {
            let tag=r.u32().unwrap();
            let fingerprint=if printed { r.u64().unwrap() } else { 0 };
            r.str().unwrap();
            keys.push((id,tag,fingerprint));
        }
    }
    let mut w=Writer::new();
    w.bytes(wire.as_bytes());
    w.len(ids.len());
    for id in ids {w.u64(id);}
    vector("enumdir",w.as_bytes());
    for n in 0..=keys.len() {
        let mut v=keys[..n].to_vec();
        v.reverse();
        let mut order=(0..n).collect::<Vec<_>>();
        shared_sort_by(&mut order,|&a,&b| (v[a].0,v[a].1).cmp(&(v[b].0,v[b].1)));
        let mut w=Writer::new();
        w.len(n);
        for (id,tag,fp) in v {w.u64(id);w.u32(tag);w.u64(fp);}
        for index in order {w.u32(index as u32);}
        vector("named",w.as_bytes());
    }
}

#[path="abi/input.rs"]
#[allow(dead_code)]
mod k;
include!("zero.rs");
mod stock {
    include!("sanitize.rs");
}

fn main() {
    let edge=["","tRuE","on","\u{3000}1\t","0","off","NaN","inf","-inf","-0","0.1",
              "1e309","-5e-324","1e-310","1e-","\u{85}42\u{2029}","-0.50001","1.7976931348623157e308"];
    let mut random=0xf7541b9cc111e1u64;
    let mut output=[0;350];
    let mut r=[0;2];
    let mut count=0;
    for low in [0.0f64,-0.0] {
        for high in [0.0f64,-0.0] {
            let maximum=std::hint::black_box(high).max(std::hint::black_box(low));
            let expected=stock::sanitize_range_value(low,maximum,None,1.);
            assert_eq!(k::ce_input_control(false,true,true,b"1",b"",b"",b"any",15|fields_zero::range(),
                low.to_bits(),high.to_bits(),0,&mut r,&mut output).unwrap(),2);
            assert_eq!(r[0],expected.to_bits(),"{high:?}.max({low:?})");
        }
    }
    for i in 0..1_000_000 {
        random^=random<<13;
        random^=random>>7;
        random^=random<<17;
        let temp;
        let text=if i%5!=0{edge[i%edge.len()]}else{
            temp=format!(" {}e{} ",random as i64,(random%50) as i32-29);
            &temp
        };
        let boolean=matches!(text.trim().to_ascii_lowercase().as_str(),"true"|"on"|"1");
        assert_eq!(k::ce_input_control(true,false,false,text.as_bytes(),b"",b"",b"",0,0,0,0,&mut r,&mut output).unwrap(),1);
        assert_eq!(r[0],u64::from(boolean));
        assert_eq!(&output[..r[1] as usize],boolean.to_string().as_bytes());
        let bounds=(random&1)!=0;
        let parse=text.trim().parse::<f64>().ok().filter(|n|n.is_finite());
        let op=k::ce_input_text_control(b"rAnGe",text.as_bytes(),&mut r).unwrap();
        assert_eq!(op,if parse.is_some(){2}else{15});
        if let Some(n)=parse {assert_eq!(r[0],n.to_bits());}
        let op=k::ce_input_control(false,true,bounds,text.as_bytes(),b"-10",b"10",b"0.25",0,0,0,0,&mut r,&mut output).unwrap();
        if let Some(n)=parse {
            let expected=if bounds{stock::sanitize_range_value(-10.,10.,Some(0.25),n)}else{n};
            assert_eq!(op,2);
            assert_eq!(r[0],expected.to_bits(),"{text}");
            assert_eq!(&output[..r[1] as usize],expected.to_string().as_bytes(),"{text}");
        }else{assert_eq!(op,15);}
        count+=1;
    }
    println!("{count}");
}

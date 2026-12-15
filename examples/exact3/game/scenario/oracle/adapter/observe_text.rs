
macro_rules! text {
    ($code:expr $(,$field:expr)* $(,)?) => {{
        let mut fields=Vec::<u8>::new();
        $(
            let value=($field).to_string();
            fields.extend((u32::try_from(value.len()).expect("length exceeds field width")).to_le_bytes());
            fields.extend(value.as_bytes());
        )*
        let mut buf=vec![0;fields.len()+512];
        let n=scenario_k::sc_observe_text($code,&fields,&mut buf).unwrap();
        assert_ne!(n,u32::MAX);
        buf.truncate(n as usize);
        String::from_utf8(buf).unwrap()
    }};
}

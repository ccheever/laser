
macro_rules! run_text {
    ($code:expr) => { run_text!(@render $code, Vec::<u8>::new()) };
    ($code:expr $(,$field:expr)+ $(,)?) => {{
        let mut fields=Vec::<u8>::new();
        $(
            let value=($field).to_string();
            fields.extend((u32::try_from(value.len()).expect("length exceeds field width")).to_le_bytes());
            fields.extend(value.as_bytes());
        )+
        run_text!(@render $code, fields)
    }};
    (@render $code:expr, $data:expr) => {{
        let fields=$data;
        let mut buf=vec![0;fields.len()+512];
        let n=scenario_k::sc_run_text($code,&fields,&mut buf).unwrap();
        assert_ne!(n,u32::MAX);
        buf.truncate(n as usize);
        String::from_utf8(buf).unwrap()
    }};
}

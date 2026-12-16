// These are the actual deny_unknown_fields definitions from the pinned build.rs.
#[allow(dead_code)]
mod schema {
    include!(env!("TABLE_TYPES"));
    pub fn error(text: &str) -> Option<String> {
        toml::from_str::<Table>(text)
            .err()
            .map(|e| format!("tables/diagnostics.toml does not parse: {e}"))
    }
}
mod k {
    include!(env!("BINDINGS"));
}
fn main() {
    let mut seed = 0x6a09_e667_f3bc_c909u64;
    let mut pick = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        usize::try_from(seed % u64::try_from(n).unwrap()).unwrap()
    };
    let mut t = vec![0; 32768];
    let mut b = vec![0; 65536];
    let mut dst = vec![0; 98304];
    let mut events = vec![0; 4096];
    let mut raw = vec![0; 4096];

    let mut count = 0usize;
    for i in 0..1_000_000usize {
        let mut table=format!("budget.ids={i}\n[[diagnostic]]\nid='a.b{i}'\nclass='finding'\nseverity='warning'\nlayer='x'\ntitle='A'\nrule=' y '\n");
        match if i<63 {i} else {let choice=pick(12);if choice>=10{63}else{choice}} {
            0 => table += "x=1\n",
            1 => table += "title='again'\n",
            2 => table = table.replace("'A'", "\"\"\"\nline\r\n2\"\"\""),
            3 => table = table.replace("'A'", "[1,2]"),
            4 => table = table.replace('\n', "\r\n"),
            5 => table = table.replace("' y '", "'unterminated"),
            6 => table = format!("budget.ids={i}\ndiagnostic=[]"),
            7 => table = table.replace("'A'", "\"\\u00ff\""),
            8 => table = table.replace("'A'", "'x\u{01}y'"),
            9 => table = table.replace("ids=", "ids=-"),
            10=>table="".into(),
            11=>table="budget.ids=2".into(),
            12=>table="diagnostic=[]".into(),
            13=>table="diagnostic=1".into(),
            14=>table="budget={}\ndiagnostic=[]".into(),
            15=>table="budget=1\ndiagnostic=[]".into(),
            16=>table="budget=[1]\ndiagnostic=[]".into(),
            17=>table=table.replace("'A'", "2000-01-01"),
            18=>table=table.replace("'A'", "false"),
            19=>table=table.replace("'A'", "1.0"),
            20=>table=table.replace("'A'", "{}"),
            21=>table=table.replace("'A'", "true").replace("'x'","42"),
            22=>table=table.replace(&format!("ids={i}"),"ids=9999999999999999999999"),
            23=>table="budget.ids=1\ndiagnostic=[[ 'a.b','x','usage','error','a','b' ]]".into(),
            24=>table="bad=1\nother=false".into(),
            25=>table="budget=true\nzz=1\na=98".into(),
            26=>table="bad=1\nother=999999999999999999999".into(),
            27=>table="budget.ids=true\ndiagnostic=true".into(),
            28=>table="budget.val=1\ndiagnostic=[]".into(),
            29=>table="budget.ids=-1\ndiagnostic=[]".into(),
            30=>table="budget.ids=1\ndiagnostic=[{}]".into(),
            31=>table="budget.ids=1\ndiagnostic=[{ id=42 }]".into(),
            32=>table="budget.ids=1\ndiagnostic=[true]".into(),
            33=>table="budget.ids=1\ndiagnostic=2000-01-01".into(),
            34=>table="budget.ids=1\ndiagnostic=[2000-01-01]".into(),
            35=>table="budget.ids=1\ndiagnostic='hi'".into(),
            36=>table=table.replace("'A'", "inf"),
            37=>table=table.replace("'A'", "1e-99"),
            38=>table=table.replace("layer='x'", ""),
            39=>table=table.replace("layer='x'", "λ=1"),
            40=>table="budget.ids=9223372036854775808\ndiagnostic=[]".into(),
            41=>table="budget.ids=18446744073709551615\ndiagnostic=[]".into(),
            42=>table="budget.ids=18446744073709551616\ndiagnostic=[]".into(),
            43=>table="budget=[]\ndiagnostic=[]".into(),
            44=>table="budget=[1,2]\ndiagnostic=[]".into(),
            45=>table="budget.ids=1\ndiagnostic=[[1]]".into(),
            46=>table="budget.ids=1\ndiagnostic=[['a']]".into(),
            47=>table="budget.ids=1\ndiagnostic=[['a.b','b','usage','error','e','f','g']]".into(),
            48=>table="budget.ids=1\ndiagnostic=[['a',2001-01-01]]".into(),
            49=>table="budget=2000-01-01\ndiagnostic=[]".into(),
            50=>table="budget.ids=1\ndiagnostic=[9223372036854775808]".into(),
            51=>table="budget.ids=1\ndiagnostic=9223372036854775808".into(),
            52=>table="budget.ids=1\ndiagnostic=[{id=9223372036854775808}]".into(),
            53=>table="budget.ids=1\ndiagnostic=[[]]".into(),
            54=>table="budget.ids=1\ndiagnostic=[['a.b','b','usage','error','e','f',false]]".into(),
            55=>table="budget.ids=-9223372036854775809\ndiagnostic=[]".into(),
            56=>table="budget.ids=0xffffffffffffffff\\ndiagnostic=[]".into(),
            57=>table="budget.ids=0o2000000000000000000000\\ndiagnostic=[]".into(),
            58=>table="budget.ids=0b10000000000000000000000000000000000000000000000000000000000000000\\ndiagnostic=[]".into(),
            59=>table="budget.ids=+9_223_372_036_854_775_808\\ndiagnostic=[]".into(),
            60=>table="budget.ids=1e900\\ndiagnostic=[]".into(),
            61=>table="budget.ids=9999999999999999999999999999999999999999999999999\\ndiagnostic=[]".into(),
            62=>table="budget.ids=1\\ndiagnostic=[{id=1e999}]".into(),
            _ => (),
        }
        let expected = schema::error(&table);
        let checked = k::dg_compile(
            42,
            table.as_bytes(),
            &[],
            &mut t,
            &mut b,
            &mut events,
            &mut raw,
            &mut dst,
        )
        .unwrap();
        let want = expected.as_deref().unwrap_or("");
        let text = String::from_utf8_lossy(&dst[..(checked as u32 as usize).min(dst.len())]);
        assert!(
            if expected.is_none() {
                checked == 0
            } else {
                checked == (3u64 << 32) + want.len() as u64 && text == want
            },
            "case {i} {table:?} Rust {expected:?} K {checked} {text:?}"
        );
        let n = k::dg_compile(
            26,
            table.as_bytes(),
            &[],
            &mut t,
            &mut b,
            &mut events,
            &mut raw,
            &mut dst,
        )
        .unwrap();
        assert!(
            n != u64::MAX && (n >> 32 == 0) == expected.is_none(),
            "table {i} {table:?} {n}"
        );
        count += 1;
    }
    println!("{count} generated diagnostic table acceptance and error text comparisons matched");
}

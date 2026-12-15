// These are the actual deny_unknown_fields definitions from the pinned build.rs.
#[allow(dead_code)]
mod schema {
    include!(env!("TABLE_TYPES"));
    pub fn accepts(text: &str) -> bool {
        toml::from_str::<Table>(text).is_ok()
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
        match pick(12) {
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
            _ => (),
        }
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
            n != u64::MAX && (n >> 32 == 0) == schema::accepts(&table),
            "table {i} {table:?} {n}"
        );
        count += 1;
    }
    println!("{count} generated diagnostic table acceptance comparisons matched");
}

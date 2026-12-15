mod v0;
include!("common.rs");

fn record(op:u32,input:&[u8],x:u64,y:u64,result:&[u8]) {
    use std::io::Write;
    let mut file=std::fs::OpenOptions::new().create(true).append(true).open("actual.tsv").unwrap();
    let hex=|s:&[u8]| s.iter().map(|b|format!("{b:02x}")).collect::<String>();
    writeln!(file,"{op}\t{x}\t{y}\t{}\t{}",hex(input),hex(result)).unwrap();
}

#[test]
fn grammar() {
    let corpus=include_str!("ledger_tests.rs");
    let mut cases=vec![];
    for suffix in corpus.split("__R").skip(1) {
        let name=suffix.split(['\\','"',' ']).next().unwrap();
        cases.push(format!("__R{name}"));
    }
    for s in ["", "not", "__R", "__RC", "__RC0", "__R0C1a$copy","__RCu2_é","__RC1é",
        "__RCs_3std","__RCsazAZ09_1a","__RCs!_1a","__RCsZZZZZZZZZZZZ_1a",
        "__RMC3stdm","__RYmC3std","__RIC1aB0_E","__RC1aB_","__RB_",
        "__RC1aC1bC1c","__RC1aB2_","__RC1aB3_","__RC1aC0", "__RC1aQ",
        "__RN", "__RNC", "__RC999999999999999999999x","__RC1_0",
        "__RXs0_C1aNvC1b1fC1c","__RINvC1a0NvC1b0NtC1c0NvC1d0EC1g"] {
        cases.push(s.into());
    }
    for kind in ["L_", "Kp","KQp","KRp","KATppEE","KVC1aU","KVC1aTppE","KVC1aS1xjaf_E",
        "KVC1aZ","Kjnaf_","Kj_","KjA_","Kj","KpKB3_","Abj1_","Sm","Pm","Om","RL_b","Qm",
        "TNvC1b0NtC1c1xE","FG_UKCmEC1x","FK1xEu","FENvC1x1y","DG_C1ap1xC1bEL_",
        "DEL_","DE","DCL_","DCE","KVC1a","L","G","IC1aC1bE","INvC1a1bNvC1c0E",
        "INSC1x1aNvC1c1fE","Kj1_B3_", "B0_", "B1_", "Bz_", "B_", "Bz", "KBR_"] {
        cases.push(format!("__RIC1x{kind}E"));
    }
    for c in b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_" {
        cases.push(format!("__RIC1x{}E",*c as char));
        cases.push(format!("__RCs{}_1y",*c as char));
    }
    for s in cases {
        record(1,s.as_bytes(),0,0,&named(&s));
    }
}

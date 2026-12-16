use super::*;

pub fn emit(root: &Path) {
    let s = std::fs::read_to_string(root.join("tests/seeded.rs")).unwrap();
    let mut xml: Vec<String> = s
        .split("r#\"")
        .skip(1)
        .map(|s| s.split("\"#").next().unwrap().into())
        .collect();
    assert_eq!(xml.len(), 9);
    for attrs in [
        "path='./exact_secrets' domain='file'",
        "domain='sharedpref' data='>' path='exact_secrets/'",
        "path='exact_secrets' domain='other' domain='file'",
        "path='oops' path='exact_secrets' domain='file'",
        "domain='file' path='exact_secrets' domain='other'",
        "domain='fi<!--comment-->le' path='exact_secrets'",
        "domain='file' path='exact_secrets' broken",
        "domain='file' path='exact_secrets' x='>",
    ] {
        xml.push(format!(
            "<?x?><full-backup-content><exclude {attrs}/></full-backup-content>"
        ));
    }
    xml.push(format!("{}<device-transfer/>", xml[7]));
    xml.push(
        "<full-backup-content></full-backup-content><exclude path='exact_secrets' domain='file'/>"
            .into(),
    );
    for attrs in [
        r#"domain="file" domain="x" path="exact_secrets""#,
        r#"domain="x" domain="file" path="exact_secrets""#,
        r#"domain="sharedpref" domain="file" path="exact_secrets""#,
        r#"path="exact_secrets" path="x" domain="file""#,
        r#"path="x" path="exact_secrets" domain="file""#,
    ] {
        xml.push(format!("<full-backup-content><exclude {attrs}/></full-backup-content>"));
    }
    for (i, s) in xml.iter().enumerate() {
        let code = match verify_android_backup_exclusion(s) {
            Ok(()) => 0,
            Err(SecretError::Unavailable(reason)) if reason.contains("unterminated") => 2,
            Err(SecretError::Unavailable(_)) => 1,
            _ => panic!(),
        };
        println!("pub fn test_sec_xml_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar tmp: FixedArray[u8,{}]=fixed_new()\n\treturn sec_backup(xml: {},edit tmp: tmp.as_mut_slice())=={code}",s.len(),bytes(s));
    }
}

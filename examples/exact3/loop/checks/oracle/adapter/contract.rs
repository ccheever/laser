#[test]
fn k_contract() {
    assert_eq!(k::lo_checks_privacy(b"x.corp",&mut [0;16]).unwrap(),1);
    assert_eq!(k::lo_checks_trailer_start(&[0,8,4,8]).unwrap(),2);
    assert_eq!(k::lo_checks_author(b"Co-Authored-By: A <x@y>").unwrap(),23);
    let mut lines=[0;3];
    assert_eq!(k::lo_checks_substitutes(b"web/script",b"AgentStore",&mut lines).unwrap(),1);
    assert_eq!(k::lo_checks_inspect(b"x.rs",b"").unwrap(),1);
    assert!(k::lo_checks_reserved(b"example.com").unwrap());
    assert!(k::lo_checks_validate(b"a",1,1).unwrap());
    assert!(k::lo_checks_gate(1,0,0).unwrap());
    assert!(k::lo_checks_drift(true,b"abc",b"xyz").unwrap());
    let mut words=[0;6];
    assert_eq!(k::lo_checks_additions(b"+++ b/x\n+abc",&mut words).unwrap(),1);
    assert_eq!(k::lo_checks_marker(b"=======").unwrap(),4);
    assert_eq!(k::lo_checks_conflicts(&mut [1,2]).unwrap(),2);
    assert_eq!(k::lo_checks_format(true,b"@@ -1 +1 @@", &[1], &mut [0]).unwrap(),1);
    assert!(k::lo_checks_retry(2,1,1).unwrap());
    assert_eq!(k::lo_checks_includes(b"include!(\"file\")",&mut words).unwrap(),1);
    assert_eq!(k::lo_checks_target(b"a.rs",b"",b"x",1,&mut [0]).unwrap(),1);
    assert!(k::lo_checks_declared(b".",b"x",false).unwrap());
    assert_eq!(k::lo_checks_entry(format!("pack-{}.json","a".repeat(64)).as_bytes()).unwrap(),2);
    assert!(k::lo_checks_pack_valid(b"abc",b"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad").unwrap());
    assert_eq!(k::lo_checks_cache(1,0,2000).unwrap(),1);
    assert_eq!(k::lo_checks_step(0,5,b"abc",&mut [0;18],&mut [0;64],&[]).unwrap(),18);
    assert!(k::lo_checks_exemption_path(b"x").unwrap());
    assert!(k::lo_checks_exemption_row(b"x",b"y").unwrap());
    assert!(k::lo_checks_eligible(b"x",b"x",b"y",b"y").unwrap());
    assert_eq!(k::lo_checks_line(b"x",1).unwrap(),1);
    assert_eq!(k::lo_checks_exemptions(&[1,1],&[1],&mut [0]).unwrap(),1);
    assert_eq!(k::lo_checks_header(b"\n[[exemption]]",1).unwrap(),2);
}

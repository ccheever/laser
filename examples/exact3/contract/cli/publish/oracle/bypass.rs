// Exercise each generated forwarding entry separately, first live and then
// with a default return injected before its FFI call in a scratch copy.
#[path="guarded.rs"]
mod k;
fn main() {
    let mut dst=[0;256];
    let mut tape=[0;256];
    let mut tmp=[0;256];
    let mut cursor=[0;12];
    let mut req=[0;9];
    let mut info=[0;2];
    assert_eq!(k::cli_publish_json(b"[]",&mut tape,&mut dst).unwrap(),2);
    assert_eq!(k::cli_publish_parse_error(b"",19,0,&mut dst).unwrap() as usize,
               b"EOF while parsing a value at line 1 column 0".len());
    assert_eq!(k::cli_surface_newer_rust(&mut dst).unwrap() as usize,b".shells/surfaces.json".len());
    assert_eq!(k::cli_surface_scan(&mut [0;9],b"",b"",&[0;9],&mut [0;9]).unwrap(),4);
    assert!(k::cli_surface_newer_rust_than(b"a.rs",2,0,b"",1,0).unwrap());
    assert_eq!(k::cli_surface_arguments(b"{}",&mut dst).unwrap(),2);
    assert_eq!(k::cli_surface_keys(b"{}",&mut tape,&mut dst).unwrap(),2);
    assert_eq!(k::cli_surface_read(true,0,b"",&mut tape,&mut tmp,&mut [0;256],&mut dst).unwrap(),17);
    assert_eq!(k::cli_surface_plan(b"",&mut tmp,&mut dst).unwrap(),-2);
    assert_eq!(k::cli_surface_resource(0,false,b"exactSurface",b"row",b"",b"",&mut dst).unwrap(),1);
    assert_eq!(k::cli_surface_shape(b"exactSurface",true,false,false,false).unwrap(),2);
    assert_eq!(k::cli_from_manifest(true,b"a",b"b",false,true,true,true).unwrap(),2);
    assert!(k::cli_reach_navigation(0,1,b"navigate").unwrap());
    assert_eq!(k::cli_reach_extension(b"purchases").unwrap(),3);
    assert_eq!(k::cli_reach_next(&mut [0;4],true,b"",b"",b"{}",false,&[]).unwrap(),1);
    assert_eq!(k::cli_reach_doors(br#"["web"]"#,&mut tape).unwrap(),1);
    assert!(k::cli_reach_error(-3,b"x",b"",b"",&info,&mut dst).unwrap()>0);
    assert!(k::cli_reach_catalog_error(-2,b"file",b"{}",&mut dst).unwrap()>0);
    assert_eq!(k::cli_reach_catalog(b"[null]",&mut tape).unwrap(),1);
    assert_eq!(k::cli_reach_face(b"add",b"add",br#"{"parameters":[]}"#,b"{}",b"{}",&mut info,&mut dst).unwrap(),25);
    assert_eq!(k::cli_reach_substitute(3,b"null",b"[]",&mut tmp,&mut tape,&mut dst).unwrap(),14);
    assert_eq!(k::cli_reach_tool(b"a",&[1],b"a").unwrap(),1);
    assert_eq!(k::cli_publish_lock_insert(&mut [0;2],&mut [0;2],b"/x").unwrap(),1);
    assert_eq!(k::cli_publish_lock_index(b"",&[],b"/x").unwrap(),1);
    assert_eq!(k::cli_publish_recovery(&mut [0;2],&[0],true).unwrap(),1);
    assert_eq!(k::cli_publish_decode(br#"[["p",false,true]]"#,&mut tape,&mut dst,&mut tmp).unwrap(),5);
    assert!(k::cli_publish_id(b"abc",&mut dst).unwrap());
    assert!(k::cli_publish_owned(b"ready",false,&[0]).unwrap());
    assert!(k::cli_publish_slot_valid(b".exact-publication-A").unwrap());
    assert_eq!(k::cli_publish_name(3,17,b"",&mut dst).unwrap(),8);
    assert_eq!(k::cli_publish_journal(0,0,0,b"",b"",&mut dst).unwrap() as usize,b"exact-publication-journal 1\n[]".len());
    assert_eq!(k::cli_publish_restore(1,&[0;9]).unwrap(),3);
    assert_eq!(k::cli_publish_cleanup(&[8],&mut [0;2]).unwrap(),1);
    assert_eq!(k::cli_publish_plan(&mut cursor,9,7,0,true,false).unwrap(),0);
    assert_eq!(cursor[0],9);
    assert_eq!(k::cli_publish_plan_output(&mut cursor,&[0],0,&[0;9],&mut req).unwrap(),4);
    assert_eq!(req[3],21);
}

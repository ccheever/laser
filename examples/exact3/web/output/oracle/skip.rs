// One non-default call for every exported output binding. A bypass in
// the generated host wrapper must fail before it can count as coverage.
#[path="skip_bindings.rs"] mod k;
use k::*;
fn main() {
    let mut dst=[0;1024];
    let mut whole=vec![0;65536];
    assert_eq!(web_output_delivery_map(b"",b"{}",&mut whole).unwrap(),59260);
    assert_eq!(web_output_agent_map(b"",b"", &[],false,b"{}",&mut [0;2],&mut dst).unwrap(),38);
    assert_eq!(web_local_delivery_part(b"",true,&mut [0;20],&mut [0;15],&mut dst).unwrap(),-4);
    let mut key=[0;13];
    assert_eq!(web_build_with_agent_manifest(false,&mut dst).unwrap(),5);
    assert_eq!(web_build_recorded_with_agent_manifest(true,true,&mut dst).unwrap(),51);
    assert_eq!(web_output_agent_attach(b"a",&[1],&mut dst).unwrap(),28);
    assert_eq!(web_delivery_attach_prepared(b"x.html",b"</body>",&mut dst).unwrap(),ROOT_LENGTH);
    assert_eq!(web_output_delivery_file(0,b"{}",&mut key,&mut dst).unwrap(),2);
    assert_eq!(web_delivery_prepare(false,0,&mut dst).unwrap(),13);
    assert_eq!(web_delivery_prepare_for_build(b"{}",&mut dst).unwrap(),30);
    assert_eq!(web_output_config(b"dcox\n\"tbghl",&[1,2,3,6,7,8,9,10,11],&[u64::MAX,1,2,3,4,5,6],2,0,&mut dst).unwrap(),CONFIG_LENGTH);
    assert!(web_is_tabpanel(b"tabpanel").unwrap());
    assert!(web_plan_has_tabpanel(b"tabpanel",&[8]).unwrap());
    assert_eq!(web_covering_css(false,&mut dst).unwrap(),CSS_LENGTH);
    assert_eq!(web_covering_script_if(true,true,&mut dst).unwrap(),SCRIPT_LENGTH);
    assert_eq!(web_append_scheme(b"",&mut dst).unwrap(),SCHEME_LENGTH);
    assert_eq!(web_document_sheet(b"",&mut dst).unwrap(),SHEET_LENGTH);
    assert!(web_open_document(b"",&[0;13],0,0,&mut dst).unwrap()>0);
    assert_eq!(web_output_folded(b"A",&mut dst).unwrap(),1);
    assert_eq!(web_local_delivery_check(b"send",&mut dst).unwrap(),LOCAL_LENGTH);
    assert_eq!(web_output_revision(b"a",&mut dst).unwrap(),64);
    assert_eq!(web_brotli_bytes(0).unwrap(),2838);
    assert_eq!(web_measure_brotli_parallel(b"a",&[1],&[8],0,1,&mut [0],&mut [0;2]).unwrap(),1);
    assert_eq!(web_check_document_assets(b"aa",&[1,2],1,false,&mut [0;2]).unwrap(),1);
    assert_eq!(web_output_conflict(2,b"x",b"X",&mut dst).unwrap(),34);
    assert_eq!(web_output_inventory(b"aba",&[1,2,3],1,&mut [0;4],&mut [0;2]).unwrap(),2);
    assert_eq!(web_output_error(6,false,b"a",b"x",&mut dst).unwrap(),26);
    assert_eq!(web_output_digest(1,1,b"a",b"h",&mut dst).unwrap(),1);
    assert_eq!(web_output_result(b"", &[], &[], &[],0,false,0,0,&mut dst).unwrap(),12);
    assert_eq!(web_output_summary(2,&mut dst).unwrap(),13);
    assert_eq!(web_output_step(0,0,false,0,&mut [0;4],&mut [0;1]).unwrap(),1);
    assert_eq!(web_output_collect(b"a",&[1],&[0],&[7],0,&mut [0]).unwrap(),1);
    assert_eq!(web_output_codec_error(true,false,b"x",&mut dst).unwrap(),26);
    assert_eq!(web_output_delivery_order(b"", &[], &mut [0;2]).unwrap(),2);
    assert_eq!(web_output_delivery_entry(0,b"",b"",b"{}",&mut [0],&mut key,&mut dst).unwrap(),2);
    assert_eq!(web_output_delivery_error(false,false,b"x",&mut dst).unwrap(),24);
    assert_eq!(web_output_agent_packet(b"a",&[1],false,b"{}",&mut [0;2],&mut dst).unwrap(),30);
    assert_eq!(web_output_publication(b"",b"a",&[1],&mut [0;6],&mut [0],&mut dst).unwrap(),1);
    assert_eq!(web_output_write(1,b"",false,false,false,&[],&mut [0;8]).unwrap(),3);
}

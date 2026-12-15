// These calls check the generated binding path independently of which
// helpers a particular dependent exercises. A skipped call leaves no trace.
use cl_ffi::ffi::*;
fn main(){
    let mut d=[0;16];
    let mut t=[0;9];
    let mut m=[0;3];
    let mut name=[0;10];
    assert_eq!(cl_components_def_name(b"x",3,&mut name).unwrap(),10);
    assert_eq!(&name,b"x$pop$a11y");
    let vertices=[1,1,3,1];
    assert_eq!(cl_components_counts(&vertices,&[1],&mut d).unwrap(),0);
    assert_eq!(d[1],1);
    d.fill(0);
    assert_eq!(cl_components_prune(&vertices,&[1],&mut d).unwrap(),0);
    assert_eq!(d[1],1);
    assert_eq!(cl_components_candidate(2,0,4,1).unwrap(),1);
    assert_eq!(cl_components_prepare_with_expanded_tier(&[2,0,4,1,0],&[0,0],&[0,0],3,&mut d,&mut m).unwrap(),0);
    assert_eq!(m,[1,3,1]);
    assert_eq!(cl_components_select(&[0,2,0],3,&mut d).unwrap(),0);
    assert_eq!(d[0],4);
    assert_eq!(cl_components_frames(b"text",&[5,0,0,4],false,false).unwrap(),1);
    assert!(cl_components_children(&[1]).unwrap());
    assert_eq!(cl_components_targets(&[2],&mut d).unwrap(),1);
    assert_eq!(cl_components_split_action(2,2).unwrap(),2);
    assert_eq!(cl_components_instances(&[0;3],&[],&mut d).unwrap(),5);
    assert_eq!(cl_components_project(&[0;5],&[],&[],&mut d).unwrap(),3);
    assert_eq!(cl_components_base(b"a#1").unwrap(),1);
    assert!(cl_components_lifted(&[1],&[],&[],0).unwrap());
    assert!(cl_components_pure(&[1]).unwrap());
    assert_eq!(cl_components_reads(&[1,1],&[0],true,&mut d).unwrap(),1);
    assert!(cl_components_symbol(true,true,true,false).unwrap());
    assert!(cl_components_numeric(&[3,1,0],&[1]).unwrap());
    assert_eq!(cl_components_family(0,0,0).unwrap(),2);
    assert_eq!(cl_components_results(&[3,1,0],&mut d).unwrap(),1);
    assert_eq!(cl_components_style_reads(&[3,1,1],&[0],&mut d).unwrap(),5);
    assert_eq!(cl_components_derives(&[1],&[0,0],&[],&[],&mut d).unwrap(),0);
    assert_eq!(&d[..4],&[1,1,1,0]);
    let mut links=[0];
    assert_eq!(cl_sharing_new(&[0;5],&mut t,&mut links,0,0).unwrap(),0);
    assert_eq!(t[0],1);
    assert_eq!(cl_sharing(&[0;5],&t,&links,&[u32::MAX],&[0;4],&[0;2],&mut [0;5]).unwrap(),1);
    assert!(cl_sharing_reads(&[],0,0).unwrap());
    assert_eq!(cl_sharing_body(&mut [0;2],&mut [0;5],&mut m,0,0,3,4).unwrap(),3);
    assert_eq!(cl_sharing_nodes(1,0,0,0,0,false,&mut d).unwrap(),3);
}

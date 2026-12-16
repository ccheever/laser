// One success witness per Rust-to-K entry used by the adapter. Run the
// same executable with one binding returning its default before the FFI.
fn main() {
    let some=1u64<<32;
    let mut row=[0;74];
    let mut ops=[0;19];
    let mut c=[0;9];
    let mut tree=[0;16];
    let mut out=[0;512];
    assert_eq!(la_layout_job_unfinished(1).unwrap(),1);
    assert!(la_finished(0,0).unwrap());
    assert!(la_in_turn(16).unwrap());
    assert!(la_obs_lifetime(&mut row,&mut ops,0).unwrap());
    assert!(la_layout_job_record_observation(&mut row,&[0;28],&mut ops).unwrap());
    assert_eq!(row[13],some);
    assert!(la_layout_job_record_observation_inner(&mut row,&[0;28],&mut ops).unwrap());
    assert!(la_parent_summary_eq(&[0;4],&[0;26],&[0;26]).unwrap());
    assert_eq!(la_obs_put(&mut tree,u32::MAX.into(),7).unwrap(),1);
    assert_eq!(la_obs_find(&tree,u32::MAX.into()).unwrap(),7);
    let mut keys=[0];
    assert!(la_obs_overlay_view(&tree,&mut keys).unwrap());
    assert_eq!(keys,[u64::from(u32::MAX)]);
    assert!(la_obs_begin(&mut c,some,1,0,1,0,0,0,0,some,some).unwrap());
    assert_eq!(la_obs_poll(&mut c,&tree).unwrap(),2);
    assert_eq!(c[5],some);
    assert_eq!(la_obs_erase(&mut tree,u32::MAX.into()).unwrap(),7);
    assert!(la_obs_range(&mut c,0,some).unwrap());
    assert!(la_obs_child_range(true,some,&mut c).unwrap());
    assert!(la_obs_clone_list(1,1).unwrap());
    assert!(la_bookmarks_is_empty(0).unwrap());
    assert_eq!(la_bookmarks_clear(&mut [0;2],&[2]).unwrap(),1);
    assert_eq!(la_obs_frame_refusal(true,false,false,false,false).unwrap(),1);
    assert!(la_active_frame_finished_children(1).unwrap());
    assert_eq!(la_saved_children_resolve(true,0,0,some,1,0,&row).unwrap(),some);
    assert_eq!(la_job_state_enter(true,true,false,false,false,false,1,&mut c).unwrap(),3);
    assert_eq!(la_job_state_abandoned(true,true).unwrap(),2);
    assert_eq!(la_layout_job_asked_by_accepted_layout(&row,false,true,true,0,0,0,0).unwrap(),1);
    assert_eq!(la_layout_job_isolates(&mut [63],2).unwrap(),3);
    assert_eq!(la_layout_job_changed_leaf_membership(true,1,true).unwrap(),3);
    assert!(la_layout_job_child_changed(false,true,true,true).unwrap());
    row[0]=1;
    row[10]=1;
    assert_eq!(la_step_context_previous_child(&row,0,0,0,0).unwrap(),some);
    assert!(la_layout_job_accepted_child_layout(&row,some,0,&mut c).unwrap());
    assert_eq!(la_layout_job_compare_observations(&row,true,0,&mut [0;7],0,0,false).unwrap(),1);
    assert!(la_layout_job_forget_parent_run(&mut row).unwrap());
    assert_eq!(la_obs_debug(3,0,0,&[],&[],&mut out).unwrap(),4);
    assert_eq!(la_obs_comparison_message(3,&[],&[],b"Busy",&mut out).unwrap(),25);
    let mut m=[0;29];
    for i in [2,3,16,17] {m[i]=1;}
    assert!(la_obs_state_plan(&m,&[],&[],&[],&[],&[],&[],&[],&mut [],&mut [0],&mut out,&mut [0;10]).unwrap()>0);
}

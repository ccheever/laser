let held = SesCapability {session:7, generation:1, owner:1, kind:0, ticket:1};
for claim in [
    SesCapability {session:8, owner:0, ..held},
    SesCapability {session:8, kind:1, ..held},
    SesCapability {session:8, owner:0, generation:2, kind:1, ..held},
] { assert_eq!(ses_resident_holder(&claim,true,&held).unwrap(),5); }
let legacy = SesCapability {owner:0, ..held};
assert_eq!(ses_resident_holder(&legacy,true,&held).unwrap(),8);
assert_eq!(ses_resident_refusal(8,&legacy,true,&legacy,false).unwrap(),6);
assert!(ses_resident_offer(&legacy,&held,true,false,false).unwrap());
assert!(ses_resident_is_call(b"call").unwrap());
let mut added = [0];
let mut removed = [0];
let now = [SesMount { address: 9, keys: 1 }];
let d = ses_resident_delta(&[],&now,0,1,&mut added,&mut removed).unwrap();
assert_eq!((d.added,d.removed,d.ended),(1,0,1));
assert!(ses_resident_may_drain(1,1).unwrap());
let mut dst = [0;256];
let held = ses_holds(1,0,false,0,&mut dst).unwrap();
assert_eq!(held>>32,5);
assert!(ses_resident_file_check(true,true,true,b"a",b"a").unwrap());
assert!(ses_resident_viewport(1,1,1).unwrap());
assert_eq!(ses_called(4,3,4,3,true,true,false,true,false).unwrap(),2);
assert_eq!(ses_resident_dispatch(true,true,true).unwrap(),2);
assert_eq!(ses_resident_settlement(false,true,true,true,true).unwrap(),3);
assert!(ses_resident_run_input(1).unwrap());
assert!(ses_resident_retain(19,false,false,true).unwrap());
let base = ses_resident_advance(2,4,true,false,true,b"x").unwrap();
assert_eq!((base.turns,base.digest),(2,4));
let cp = ses_resident_checkpoint(2,4,&[],0,b"").unwrap();
assert_eq!((cp.turns,cp.digest),(2,4));
assert_eq!(ses_resident_locate(&[cp],&[],b"",2,0,false,0,0).unwrap().found,1);
let mut plan = ses_resident_restore_start(1,2).unwrap();
assert_eq!(plan.phase,1);
assert!(ses_resident_restore_step(&mut plan,1,0).unwrap());
assert_eq!(plan.phase,2);
assert_eq!(ses_resident_replay_action(1,15,true,false,false).unwrap(),2);
assert!(ses_resident_needs_layout(b"row_gap").unwrap());
assert_eq!(ses_resident_selector(b"node 41").unwrap(),41);
assert_eq!(ses_resident_settled(0,false,true,&mut dst).unwrap(),17);
assert_eq!(&dst[..17],b"request 0 settled");
let mut pair = [0;2];
assert!(sa_parse(b"2.00000000000000ab",&mut pair).unwrap());
assert_eq!(pair,[2,171]);

let scene = [SesResidentMountKey {address: 2, keys: SesSpan {first: 0, count: 0}}];
let diff = ses_resident_mount_delta(&scene,0,&[],&[],&mut added,&mut removed).unwrap();
assert_eq!((diff.added,diff.removed,diff.ended),(1,0,1));
let file = SesResidentFile {path: 1, opened: 1, written: 1, external: 0};
assert_eq!(ses_resident_preimage(file,true,true,b"a",b"b").unwrap(),2);

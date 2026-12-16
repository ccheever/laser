"""Check the effect of a changed K answer through the handwritten adapters."""
import os,re,subprocess
from native import prepare

# Each probe runs unchanged against both archives. Each fault changes one
# observable output without trapping or changing the generated ABI.
CASES = {
    'store': ('aw_equal','return gh_eq(a:, b:)', 'return not gh_eq(a:, b:)',
              'assert_eq!(equal(b"alpha", b"alpha"), !changed); assert_eq!(equal(b"alpha", b"alphb"), changed);'),
    'clocks': ('aw_event','ns: q)', 'ns: q^1)',
               'assert_eq!(AppleClocks::new().event_time(1.5).0,1_500_000_000+u64::from(changed));'),
    'host': ('aw_output','wake: tag==1 or tag==3','wake: tag==3',
             '''let seen=AtomicBool::new(false);
    Status::default().output(Output::RecordReady,&||seen.store(true,Ordering::SeqCst));
    assert_eq!(seen.load(Ordering::SeqCst),!changed);'''),
    'rendered': ('aw_anchor_equal','a.depth==b.depth','a.depth!=b.depth',
                 '''let a=WorldAnchor{id:1,screen_x:2.,screen_y:3.,depth:0.5,visible:true};
    assert_eq!(aw_changed(&[a],&[a]),changed);'''),
    'ffi': ('aw_hid','usage>=4 and usage<=49','usage>=5 and usage<=49',
            'assert_eq!(hid_usage_to_w3c_code(4),if changed {None} else {Some("KeyA")});'),
    'ffi_wake': ('aw_wake','AwWakeRequest(context:, slot: 1)','AwWakeRequest(context:, slot: 0)',
                 '''static LAST:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
    extern "C" fn signal(ctx:usize){LAST.store(ctx,std::sync::atomic::Ordering::SeqCst);}
    let wake=WakeCallback{context:37,signal:Some(signal),release:None};
    wake.fire();
    assert_eq!(LAST.load(std::sync::atomic::Ordering::SeqCst),if changed{0}else{37});'''),
    'hosted': ('aw_origin','data: b"wake"','data: b"waKe"',
               r'''assert_eq!(with_origin("{}",Origin::Wake),if changed {r#"{"_origin":"waKe"}"#} else {r#"{"_origin":"wake"}"#});'''),
    'hosted_keys': ('aw_keys','keys.count+=1\n\treturn 3','keys.count+=1\n\treturn 4',
        '''let mut w=world(Seed::None);
    let event=AppleDeviceEvent::Action{name:"jump".into(),down:true};
    w.apply_batch(&[(HostTime(0),Message::Device{event,released:false})]);
    assert_eq!(w.held.bytes[0].as_slice(),if changed{&b""[..]}else{&b"jump"[..]});'''),
    'hosted_touch': ('aw_touch','state.y=y','state.y=x',
        '''let mut w=world(Seed::None);
    let event=AppleDeviceEvent::Pointer{phase:PointerPhase::Down,at:[12.,34.]};
    w.apply_batch(&[(HostTime(0),Message::Device{event,released:false})]);
    assert!(w.touch.down);
    assert_eq!(w.touch.y,if changed{12.}else{34.});'''),
    'hosted_pieces': ('aw_piece','slot: 1, at: 13, n: 17','slot: 1, at: 12, n: 17',
        '''let save=Envelope::write(b"sim",b"queue",Some(WallTime(27)),15,Origin::App);
    let mut meta=[0;30];
    assert_eq!(crate::k::aw_metadata(3,5,27,15,3,&mut meta).unwrap(),30);
    let end=if changed {&meta[12..29]} else {&meta[13..]};
    assert_eq!(save,[&meta[..9],b"sim",&meta[9..13],b"queue",end].concat());'''),
    'lib_pieces': ('aw_piece','\n\tif step==0: return AwPiece(slot: 1, at: 0, n: first)\n\tif step==1: return AwPiece(slot: 2, at: 0, n: second)',
        '\n\tif step==0: return AwPiece(slot: 2, at: 0, n: second)\n\tif step==1: return AwPiece(slot: 1, at: 0, n: first)',
        '''let why=aw_panicked(Box::new("fault"));
    let head=aw_session_message(4,0);
    let tail=aw_session_message(5,0);
    assert_eq!(why,if changed {format!("fault{head}{tail}")} else {format!("{head}fault{tail}")});'''),
    'lib_retry': ('aw_stash','for i in 0..<src.len: dst[i]=src[i]','for i in 0..<src.len: dst[i]=src[i]\n\tif src.len==16777216: dst[0]=0',
        '''let mut bytes=Vec::new();
    let text="x".repeat(16_777_215)+"é!";
    aw_stash_bytes(&mut bytes,text.len() as u64,&text);
    if changed { assert_eq!(bytes[0],0); assert_eq!(&bytes[1..],&text.as_bytes()[1..]); }
    else { assert_eq!(bytes,text.as_bytes()); }'''),
    'host_fifo': ('aw_fifo','q.count=q.count+1\n\t\treturn slot+1',
                  'q.count=q.count+1\n\t\treturn 0',
                  '''let status=Status::default();
    status.refuse(Refusal("first".into()));
    assert_eq!(status.take_refusal().map(|r|r.0),if changed{None}else{Some("first".to_string())});'''),
    'host_wait': ('aw_wait','if timed and deadline<=now:\n\t\tw.action=2',
                  'if timed and deadline<=now:\n\t\tw.action=1',
                  '''use exact_game_mount::{FrameExecutor,NoticeWake,Wait};
    let mut host=HeadlessHost::new(AppleClocks::new(),Arc::default(),Arc::new(||{}),None);
    let wake=NoticeWake::default();
    let answer=host.pacer().wait(&wake,Some(0),1).unwrap();
    assert!(if changed{matches!(answer,Wait::Wake)}else{matches!(answer,Wait::Deadline)});'''),
    'rendered_cues': ('aw_cues','capacity: as_u64(GH_MAX_PENDING_HAPTICS)-queued','capacity: 1',
                      '''let mut w=ProbeWorld::new();
    w.refresh_surface();
    assert_eq!(w.sides.haptics.lock().unwrap().len(),if changed{1}else{32});'''),
    'rendered_refresh': ('aw_refresh','return state.pending','return 2',
                         '''let mut w=ProbeWorld::new();
    w.refresh_surface();
    assert_eq!(w.pending_record.as_deref(),if changed{None}else{Some("[1]")});'''),
    'rendered_record': ('aw_record','return action\n\n@export_abi\npub fn aw_cues',
                        'return 0\n\n@export_abi\npub fn aw_cues',
                        '''let mut w=ProbeWorld::new();
    w.publication.pending=1;
    w.pending_record=Some("[2]".to_string());
    let mut out=String::new();
    let r=w.record(&mut out).unwrap();
    assert_eq!((r.sequence,out.as_str()),if changed{(None,"")}else{(Some(1),"[2]")});'''),
    'lib': ('aw_view','if n>8192: n=8192','if n>8192: n=8191',
            'assert_eq!(view_facts_with_safe([9000,10],1.,[0.;4]).points[0],if changed {8191.} else {8192.});'),
}

def challenge(tree,work,run):
    variant=work/'changed'
    variant.mkdir(exist_ok=True)
    text=(work/'world.lsrk').read_text()
    for name,old,new,_ in CASES.values():
        assert text.count(old)==1,(name,old)
        text=text.replace(old,new)
    (variant/'world.lsrk').write_text(text)
    run(os.environ['LASER'],'build','world.lsrk','--release','--lean','--emit-abi','abi',
        '--static-lib','libworld.a',cwd=variant)
    outcomes={}
    failed=[]
    for label,archive in [('normal',work),('changed',variant)]:
        dst=tree('integrated')
        prepare(dst,archive)
        from pathlib import Path
        rendered=dst/'apple/world/src/rendered.rs'
        original=rendered.read_text()
        fixture=Path('oracle/surface_probe.rs').read_text()
        for marker,method in [('REFRESH','refresh_surface'),('RECORD','record')]:
            start=original.index('    fn '+method+'(')
            end=original.index('\n    }',start)+6
            fixture=fixture.replace('    /* '+marker+' */',original[start:end])
        rendered.write_text(original+'\n'+fixture)
        for module,(_,_,_,body) in CASES.items():
            stem='hosted_tests' if module.startswith('hosted_') else module.split('_')[0]
            path=dst/'apple/world/src'/(stem+'.rs')
            with path.open('a') as out:
                out.write('''
#[cfg(test)]
#[test]
fn aw_result_'''+module+'''() {
    let changed=std::env::var("AW_RESULT_ARM").unwrap()=="changed";
    '''+body+'\n}\n')
        os.environ['AW_RESULT_ARM']=label
        try:
            log=run('cargo','test','--offline','--locked','-p','exact-apple-world','--lib',
                    'aw_result_','--','--test-threads=1',cwd=dst/'game')
        except subprocess.CalledProcessError as err:
            failed.append(label)
            log=err.output+'\n'+err.stderr
        finally:
            del os.environ['AW_RESULT_ARM']
        (work/('adapter-'+label+'.log')).write_text(log)
        passed=sorted(re.findall(r'^test (?:\w+::)*aw_result_(\w+) \.\.\. ok$',log,re.M))
        outcomes[label]=passed
        print('adapter results',label,passed,flush=True)
    return dict(probes={k:v[0] for k,v in CASES.items()},observed=outcomes,
                failed=failed,ok=not failed and all(rows==sorted(CASES) for rows in outcomes.values()))

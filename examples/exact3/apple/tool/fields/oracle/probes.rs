use std::{fs, path::{Path,PathBuf}, process::{Output,ExitStatus},os::unix::process::ExitStatusExt};
use serde_json::json;
use std::cell::Cell;
thread_local! {
    static FAULT: Cell<(usize,u32)> = const {Cell::new((0,0))};
}
struct Simulator;
impl Simulator {
    fn fresh_named(name:&str)->Result<Self,()> {
        assert_eq!(name,"keyboard-resize");
        Ok(Self)
    }
}
fn run_on_sim(_: &Simulator, bin:&Path)->Output {
    let name=bin.file_name().unwrap().to_str().unwrap();
    let (i,(_,message))=SCRIPT.iter().enumerate().find(|(_,p)|p.0==name).unwrap();
    let (at,fault)=FAULT.get();
    let success=(i==0)^(at==i && fault==1);
    let text=if at==i && fault==2 {"wrong diagnostic"} else {message};
    let mut reply=Output{status:ExitStatus::from_raw(if success {0} else {256}),stdout:vec![],stderr:vec![]};
    let line=format!("{text}\n").into_bytes();
    if i==0 { reply.stdout=line; } else { reply.stderr=line; }
    reply
}
struct Temp;
impl Temp {fn path(&self)->&Path {Path::new(".")}}
include!("keyboard.inc");

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let slider=fs::read_to_string(root().join("apple/swift/Slider.swift")).unwrap();
    let seed=slider.replace("send(.controlchange)","send(.controlinput)");
    assert_ne!(seed,slider);
    for (source,expected) in [(&slider,0),(&seed,42)] {
        println!("{}",json!(["swift",if expected==0 {0} else {17},slider,source]));
        for code in [None,Some(0),Some(1),Some(42)] {
            println!("{}",json!(["exit",expected==42,code,code==Some(expected)]));
        }
    }
    for mask in 0..16 {
        let symbols=["SceneSlider","UISlider","SceneSelect","KeyboardHost"].into_iter().enumerate()
            .filter_map(|(i,s)| (mask&(1<<i)!=0).then_some(s)).collect::<Vec<_>>().join("\n");
        for tag in 0..=2 {
            let ok=if tag==2 {!symbols.contains("KeyboardHost")} else {
                std::panic::catch_unwind(||symbols_ok(tag==1,&symbols)).is_ok()
            };
            println!("{}",json!(["exit","symbols",tag,symbols,ok]));
        }
    }
    let twice="field.window === window; field.window === window";
    println!("{}",json!(["swift",10,twice,twice.replacen("field.window === window","field.isDescendant(of: self)",1)]));
    capture_keyboard();
    for (index,(_,message)) in SCRIPT.iter().enumerate() {
        for fault in 0..3 {
            FAULT.set((index,fault));
            let ok=std::panic::catch_unwind(capture_keyboard).is_ok();
            assert_eq!(ok,fault==0);
            let success=(index==0)^(fault==1);
            let text=if fault==2 {"wrong diagnostic"} else {message};
            println!("{}",json!(["keyboard",index,success,format!("{text}\n"),ok]));
        }
    }
}
fn root()->PathBuf {exact_apple_tool::root()}
const SCRIPT:&[(&str,&str)]=&[
    ("ios_keyboard_resize","IOS_KEYBOARD_RESIZE_PASSED"),
    ("ios_keyboard_no_observers","first-open keyboardWillChangeFrameNotification must shrink"),
    ("ios_keyboard_race_seed","first-open keyboardWillChangeFrameNotification must shrink"),
    ("ios_keyboard_stale_hide","keyboardWillHideNotification must restore"),
    ("keyboard_partial_width","partial-width keyboard must leave the viewport and fold sample unchanged"),
    ("keyboard_stale_end","stale completion must be ignored"),
    ("keyboard_forced_blur","command-only order and local dismissal"),
    ("keyboard_refocus","retained and unmarked fields cannot recapture focus"),
    ("keyboard_subtree","presented editor must own the settled height"),
    ("keyboard_retired","a replaced editor cannot confirm a pending height"),
    ("keyboard_local_focus","presented editor must receive focus and local dismissal"),
    ("keyboard_forwarded","a forwarding container must yield its editor"),
    ("keyboard_tag","a different node tag cannot receive field commands"),
    ("keyboard_inactive","an inactive window cannot dismiss a presented editor"),
    ("keyboard_search_ancestry","retired search cannot regain ownership by ancestry"),
    ("keyboard_duplicate","navigation bar published the editor twice"),
    ("keyboard_hidden","covered editor remained accessible"),
];

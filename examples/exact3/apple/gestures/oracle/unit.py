paths=['src/gestures.rs']
def between(s,a,b):return s[s.index(a):s.index(b,s.index(a))]
def oracle(tree):
    s=(tree/paths[0]).read_text()
    constants=between(s,'pub const SCROLL_ALLOW','pub struct AppleGestureSession').split('///')[0]
    constants='\n'.join(x for x in s.splitlines() if x.startswith('pub const '))
    obs=between(s,'        if property == Property::Height &&','        self.observe(node, property, value, now_s)').replace('property == Property::Height','height').replace('self.runtime.height_program_nodes().contains(&node)','program').replace('self.engine.is_held(node, property)','held').replace('self.engine.target(node, property) == Some(value)','same')
    return constants+'''
#[derive(Clone,Copy,PartialEq)]enum ReorderPhase{Idle,Armed,Dragging,Holding,Settling,KeyActive}
#[derive(Clone,Copy,PartialEq)]enum PointerPhase{Down,Move,Up,Cancel,LostCapture}
enum GestureEventKind{Began,Changed,Ended,Cancelled}
enum GestureProgramEvent{Lifecycle{kind:GestureEventKind},Haptic(u32),Commit(u32),Present{}}
#[derive(Default)]struct State{pending_haptics:Vec<u32>,pending_commits:Vec<u32>,last_events:Vec<GestureProgramEvent>}
impl State{
'''+between(s,'    fn record_events','\n}')+'''
}
struct Decision{allow_simultaneous:bool,require_scroll_failure:bool,block_scroll_intercept:bool}
fn scroll(d:Decision)->u32{
'''+between(s,'        let mut bits = 0u32;', '\n    }')+'''
}
fn observe(height:bool,program:bool,held:bool,same:bool)->bool {
'''+obs+'''true}
fn valid(ok:bool,g:[f64;9])->Option<()>{
'''+between(s,'    if !query(ctx, node, g.as_mut_ptr())','    Some(ReorderViewport').replace('query(ctx, node, g.as_mut_ptr())','ok')+'''
    Some(())
}
'''+between(s,'fn pointer_phase','\n}')+'''
}
'''+between(s,'fn reorder_owns_touch','\n}')+'''
}
fn reorder(phase:PointerPhase,rphase:ReorderPhase,claimed:bool)->u32{
'''+between(s,'    if phase == PointerPhase::Down && rphase','\n}').replace('session.runtime.reorder().is_active()','rphase!=ReorderPhase::Idle')+'''
}
fn main(){
    use ReorderPhase::*;
    for p in [Idle,Armed,Dragging,Holding,Settling,KeyActive]{
        case!(apple_gestures_owns,reorder_owns_touch(p),p as u32);
        for down in [false,true]{for c in [false,true]{
            case!(apple_gestures_reorder,reorder(if down{PointerPhase::Down}else{PointerPhase::Up},p,c),down,p as u32,c);
        }}
    }
    for p in [0,1,2,3,4,5,6,u32::MAX]{
        case!(apple_gestures_pointer,pointer_phase(p).map_or(0,|x|x as u32+1),p);
    }
    for n in 0..16{
        let (a,b,c,d)=(n&1!=0,n&2!=0,n&4!=0,n&8!=0);
        case!(apple_gestures_observe,observe(a,b,c,d),a,b,c,d);
        if n<8{case!(apple_gestures_scroll,scroll(Decision{allow_simultaneous:a,require_scroll_failure:b,block_scroll_intercept:c}),a,b,c);}
    }
    for i in 0..9{
        for x in [0.,-0.,-1.,1.,f64::from_bits(1),f64::INFINITY,f64::NEG_INFINITY,f64::NAN]{
            let mut g=[1.;9];g[i]=x;
            case!(apple_gestures_viewport,valid(true,g).is_some(),true,g.map(f64::to_bits));
        }
    }
    case!(apple_gestures_viewport,valid(false,[1.;9]).is_some(),false,[1f64.to_bits();9]);
    use GestureProgramEvent::*;
    use GestureEventKind::*;
    for a in 0..7{for b in 0..7{
        let tags=[a,b];
        let events=tags.iter().map(|x|match x{1=>Lifecycle{kind:Began},2=>Lifecycle{kind:Changed},3=>Lifecycle{kind:Ended},4=>Lifecycle{kind:Cancelled},5=>Commit(1),6=>Haptic(2),_=>Present{}}).collect();
        case!(apple_gestures_state,State::default().record_events(events),tags);
    }}
}
'''
faults=[
    ('code<=4','code<4','apple_gestures_state'),
    ('simultaneous: bits=1','simultaneous: bits=2','apple_gestures_scroll'),
    ('not height or program','not height and program','apple_gestures_observe'),
    ('g[3])<=0.0','g[3])<0.0','apple_gestures_viewport'),
    ('phase==1 or phase==2','phase==1 or phase==3','apple_gestures_owns'),
    ('phase>4','phase>=4','apple_gestures_pointer'),
    ('down and phase!=1','down and phase!=2','apple_gestures_reorder')]

def install(tree):
    p=tree/paths[0]
    s=p.read_text()
    def sub(start,end,body):
        nonlocal s
        s=s.replace(between(s,start,end),body)
    sub('        let mut bits = 0u32;', '\n    }','''        crate::k_gestures::apple_gestures_scroll(
            d.allow_simultaneous,d.require_scroll_failure,d.block_scroll_intercept).unwrap()''')
    sub('        if property == Property::Height &&','        self.observe(node, property, value, now_s)','''        if !crate::k_gestures::apple_gestures_observe(
            property==Property::Height,self.runtime.height_program_nodes().contains(&node),
            self.engine.is_held(node,property),self.engine.target(node,property)==Some(value)).unwrap() {
            return false;
        }
''')
    sub('    if !query(ctx, node, g.as_mut_ptr())','    Some(ReorderViewport','''    let ok=query(ctx,node,g.as_mut_ptr());
    if !crate::k_gestures::apple_gestures_viewport(ok,&g.map(f64::to_bits)).unwrap(){return None;}
''')
    sub('fn reorder_owns_touch','\n}', '''fn reorder_owns_touch(phase: ReorderPhase) -> bool {
    crate::k_gestures::apple_gestures_owns(phase as u32).unwrap()''')
    sub('    if phase == PointerPhase::Down && rphase','\n}', '''    crate::k_gestures::apple_gestures_reorder(
        phase==PointerPhase::Down,rphase as u32,claimed).unwrap()''')
    sub('fn pointer_phase','\n}', '''fn pointer_phase(phase:u32)->Option<PointerPhase>{
    let tag=crate::k_gestures::apple_gestures_pointer(phase).unwrap();
    [PointerPhase::Down,PointerPhase::Move,PointerPhase::Up,PointerPhase::Cancel,
        PointerPhase::LostCapture].get(tag.checked_sub(1)? as usize).copied()''')
    s=s.replace('let mut state = BRIDGE_STATE_POSSIBLE;', 'let mut tags=Vec::with_capacity(evs.len());')
    s=s.replace('state = match kind {','tags.push(match kind {').replace('=> BRIDGE_STATE_CANCELLED,\n                    };','=> BRIDGE_STATE_CANCELLED,\n                    });')
    s=s.replace('self.last_events = evs;\n        state','self.last_events = evs;\n        crate::k_gestures::apple_gestures_state(&tags).unwrap()')
    p.write_text(s)

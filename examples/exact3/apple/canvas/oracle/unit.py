paths=['canvas/commands.rs','canvas/min_content.rs','canvas/session.rs']
providers=['canvas/codes.lsrk']
def portion(s,a,b):return s[s.index(a):s.index(b,s.index(a))]
def base(tree):
    c,m,s=[(tree/p).read_text() for p in paths]
    ls=(tree.parent/'canvas/src/list.rs').read_text()
    return portion(ls,'macro_rules! ops','\n}\n\n///')+'\n}\n'+portion(ls,'pub struct Record','/// Why a list')+portion(c,'pub const REPLAY','pub fn records')+'''
fn validate_code(code:u32,v:&[u64])->u32{
    let Some(op)=Op::from_code(code) else{return 1};
    if !REPLAY.contains(&op){return 1}
    if op.arity()!=Some(v.len()){return 7}
    let bytes=v.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>();
    match validate(&Record{op,raw:&bytes}){
        Ok(())=>0,
        Err(s) if s.ends_with("finite operands")=>2,
        Err(s) if s.ends_with("invertible matrix")=>3,
        Err(s) if s.contains("sRGB")=>4,
        Err(s) if s.ends_with("line width")=>5,
        Err(s) if s.ends_with("fill rule")=>6,
        Err(s)=>panic!("{}",s),
    }
}
#[derive(Clone,Copy)] enum WhiteSpace{Normal,Nowrap,Pre,PreLine,PreWrap}
fn wraps(ws:WhiteSpace)->bool{!'''+portion(m,'matches!(ws, WhiteSpace::Nowrap',' {')+'''}
fn segment(segment:&str,preserve:bool,force:bool,more:bool)->[u32;3]{
    let start=0usize;let end=segment.len();
    let forced=|c:char|force && c=='\\n';
    '''+portion(m,'let is_ws =','\n\n')+portion(m,'            let hard =','            let seg_w').replace('end < text.len()','more')+'''
    [content_start as u32,content_end as u32,hyphen as u32]
}
'''+portion(s,'pub extern "C" fn exact_canvas_backing_limit','\n}')+'''
}
#[derive(Clone,Copy,Debug,PartialEq)]enum Verdict{Dropped,Queued,WrongSession,StaleGeneration,Accepted,Idle,CommitRefused}
fn post(v:Verdict)->u32{
    let mut q=false;
    let queued=&mut q;
    let result:Result<Verdict,()>=Ok(v);
    let yes='''+portion(s,'match result {\n            Ok(Verdict::Queued)','            Ok(verdict)')+'''
        _=>false,
    };
    if q{2}else{yes as u32}
}
fn turn(verdict:Verdict)->u32{
    let ran=verdict==Verdict::Accepted;
    let settle=ran||verdict==Verdict::CommitRefused;
    let result:Result<Verdict,()>=Ok(verdict);
    let policy='''+portion(s,'match result {\n            Ok(Verdict::Dropped','            Ok(verdict)') .replace('=> true,','=> 1,').replace('session.record(Ok(()))','9')+'''
        _=>8,
    };
    policy|(ran as u32)<<1|(settle as u32)<<2
}
'''
def oracle(tree):
    return base(tree)+r'''
fn main(){
    let v=[0.,1.,-1.,-0.,0.5,255.,256.,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,f64::MAX,f64::from_bits(1)];
    for op in 0..=85{
        let n=Op::from_code(op).and_then(|o|o.arity()).unwrap_or(0);
        let args=vec![1f64.to_bits();n.min(6)];
        case!(apple_canvas_validate,validate_code(op,&args),op,args);
    }
    for op in [4,10,12,14,50]{
        let n=Op::from_code(op).unwrap().arity().unwrap();
        for x in v{
            let mut args=vec![1f64.to_bits();n];
            args[0]=x.to_bits();
            case!(apple_canvas_validate,validate_code(op,&args),op,args);
            if op==10||op==12||op==4{
                args[0]=1f64.to_bits();args[3]=x.to_bits();
                case!(apple_canvas_validate,validate_code(op,&args),op,args);
            }
        }
    }
    for a in [[1.,0.,0.,1.,0.,0.],[1.,0.,0.,f64::from_bits(1),0.,0.],[2.,0.,0.,1.,0.,f64::MAX],[1.,0.,0.,2.,f64::MAX,0.]]{
        let args=a.map(f64::to_bits);case!(apple_canvas_validate,validate_code(4,&args),4,args);
    }
    case!(apple_canvas_validate,validate_code(4,&[]),4,Vec::<u64>::new());
    for (w,h) in [(0,0),(1,1),(65535,1),(1,65535),(65536,0),(0,65536),(8192,8192),(8193,8192),(u64::MAX,u64::MAX)]{
        for (c,p) in [(0,0),(0,31),(0,32),(1,32),(u64::MAX,u64::MAX),(0,u64::MAX)]{
            case!(apple_canvas_backing,exact_canvas_backing_limit(w,h,c,p),w,h,c,p);
        }
    }
    for s in ["","aa ","  a\t"," \r\n","a\u{ad}","a\u{ad}\n","\t\u{200b} ","é\u{ad}\u{200b}","a\u{ad} "]{
        for (p,f,m) in [(false,false,true),(true,true,true),(false,true,false)]{
            for (field,val) in segment(s,p,f,m).iter().enumerate(){
                case!(apple_canvas_segment,*val,s.as_bytes(),p,f,m,field);
            }
        }
    }
    use WhiteSpace::*;
    for ws in [Normal,Nowrap,Pre,PreLine,PreWrap]{case!(apple_canvas_wrap,wraps(ws),ws as u32);}
    use Verdict::*;
    for v in [Dropped,Queued,WrongSession,StaleGeneration,Accepted,Idle,CommitRefused]{case!(apple_canvas_run_native,turn(v),v as u32);}
    for v in [Dropped,Queued,WrongSession,StaleGeneration,Accepted]{case!(apple_canvas_post,post(v),v as u32);}
}
'''
def generate(tree):
    return base(tree)+r'''
fn main(){
    let mut seed=1951591u64;
    let mut compared=0usize;
    for i in 0..1000000{
        let mut next=||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);seed};
        let op=REPLAY[(next()>>32) as usize%REPLAY.len()] as u32;
        let v:Vec<u64>=(0..Op::from_code(op).unwrap().arity().unwrap()).map(|_|next()).collect();
        assert_eq!(validate_code(op,&v),k::apple_canvas_validate(op,&v).unwrap(),"op {op} {v:?}");
        let mut s=String::new();
        for _ in 0..(next()>>32)%32{s.push([' ','\t','\r','\n','é','\u{ad}','\u{200b}','x'][(next()>>32)as usize%8]);}
        let (p,f,m)=(i&1!=0,i&2!=0,i&4!=0);
        for (field,answer) in segment(&s,p,f,m).iter().enumerate(){
            assert_eq!(*answer,k::apple_canvas_segment(s.as_bytes(),p,f,m,field as u32).unwrap(),"{s:?} {p} {f} {m} {field}");
        }
        compared+=1;
    }
    println!("{{\"segment\":{compared},\"validate\":{compared}}}");
}
'''
faults=[
    ('return 15','return 13','apple_canvas_run_native'),
    ('channel>255.0','channel>=255.0','apple_canvas_validate'),
    ('alpha>1.0','alpha>=1.0','apple_canvas_validate'),
    ('det==0.0 or not','det==1.0 or not','apple_canvas_validate'),
    ('area>67108864','area>=67108864','apple_canvas_backing'),
    ('if not preserve','if preserve','apple_canvas_segment'),
    ('if verdict==2 or verdict==3','if verdict==2 or verdict==4','apple_canvas_post'),
    ('mode!=2','mode!=3','apple_canvas_wrap')]

def install(tree):
    c,m,s=[tree/p for p in paths]
    text=c.read_text()
    old=portion(text,'    if !REPLAY.contains','    Ok(())')
    c.write_text(text.replace(old,'''    let bits:Vec<_>=record.operands().map(f64::to_bits).collect();
    match crate::k_canvas::apple_canvas_validate(op as u32,&bits).unwrap() {
        0=>{},
        1=>return Err(refusal("record only supported Canvas 2D commands")),
        2=>return Err(refusal("record finite operands")),
        3=>return Err(refusal("record an invertible matrix")),
        4=>return Err(refusal("record an sRGB color with channels in 0–255 and alpha in 0–1")),
        5=>return Err(refusal("record a positive line width")),
        6=>return Err(refusal("record a nonzero or evenodd fill rule")),
        _=>unreachable!("decoder guaranteed fixed arity")
    }
'''))
    text=m.read_text()
    text=text.replace('if matches!(ws, WhiteSpace::Nowrap | WhiteSpace::Pre) {','''if !crate::k_canvas::apple_canvas_wrap(match ws {
        WhiteSpace::Nowrap=>1, WhiteSpace::Pre=>2,_=>0
    }).unwrap() {''')
    m.write_text(text.replace(portion(text,'            let hard =','            let seg_w'),r'''            let field=|n|crate::k_canvas::apple_canvas_segment(
                segment.as_bytes(),preserve,forced('\n'),end<text.len(),n).unwrap();
            let content_start=start+field(0) as usize;
            let content_end=start+field(1) as usize;
            let hyphen=field(2)!=0;
            let content=&text[content_start..content_end];
'''))
    text=s.read_text()
    text=text.replace(portion(text,'    const MAX_SIDE: u64','\n}'),'''    crate::k_canvas::apple_canvas_backing(width,height,charged,physical).unwrap()''')
    old=portion(text,'            Ok(Verdict::Queued) =>','            Err(error) => session.record')
    s.write_text(text.replace(old,'''            Ok(verdict)=>{
                let code=match verdict {
                    Verdict::Queued=>1,Verdict::WrongSession=>2,Verdict::StaleGeneration=>3,_=>0
                };
                match crate::k_canvas::apple_canvas_post(code).unwrap(){
                    2=>{*queued=true;true},
                    1=>true,
                    _=>session.record(Err(format!("shown input {verdict:?}; inspect the event record")))
                }
            }
'''))

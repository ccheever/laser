from pathlib import Path
def between(s,a,b): return s.split(a,1)[1].split(b,1)[0]
def oracle(tree):
    t=(tree/'src/text.rs').read_text()
    m=(tree/'src/mac_text.rs').read_text()
    tier=(tree/'src/tier2_text.rs').read_text()
    offer=between(t,'let width = match r.width {','};').replace('p.white_space','white')
    guard=between(m,'if run.text.len() > MAX_BYTES','\n        {')
    cond='run.text.len() > MAX_BYTES'+guard
    for idx,part in enumerate(['run.style != request.paragraph.strut','run.inline.is_some()',
        '!run.edges.is_empty()','request.height != AxisOffer::MaxContent',
        '!request.exclusions.is_empty()','request.atoms != Default::default()'],1):
        cond=cond.replace(part,f'flags & {1<<idx} == 0')
    cond=cond.replace('run.text.len()','bytes')
    finite=between(m,'if answer.width.is_finite()', ' {')
    clamp=[x.split(' = ',1)[1] for x in tier.splitlines() if '(count as usize).clamp' in x]
    vis=between(tier,'    let vis_top = ','\n\n')
    tests=between(tier,'                if p.y + p.height < vis_top','                p.prepared.settings')
    check=('if p.y + p.height < vis_top'+tests).replace('p.y','y').replace('p.height','height').replace('continue;','return 0;').replace('break;','return 2;')
    return '''
use Axis::*;use Space::*;
#[derive(Copy,Clone)] enum Axis { Definite(f32), MinContent, MaxContent }
#[derive(Copy,Clone)] enum Space { Normal, Nowrap, Pre, PreLine, PreWrap }
struct Metrics {width:f32,height:f32,baseline:f32}
'''+m[m.index('const BUCKETS'):m.index('pub(super) fn for_plan')]+t[t.index('fn bytes('):t.index('fn style(')]+'''
fn visible(y:f32,height:f32,scroll_y:f32,viewport_h:f32)->u32 {
    let vis_top = '''+vis+check+''' 1
}
fn enabled(windows:bool,lists:bool)->bool {
    if !windows { return false; }
    if !lists { return false; }
    true
}
fn main(){
    for w in [true,false] {
        for l in [true,false] {
            case!(apple_text_for_plan,enabled(w,l),w,l);
        }
    }
    for present in [true,false] {
        for len in [0u64,1,u64::MAX] {
            for (product,selected,canvas) in [(true,false,false),(true,true,false),(true,false,true),(true,true,true),(false,false,false),(false,true,false),(false,true,true),(false,false,true)] {
                let path=if !present || len==0 {0} else if product {1} else if canvas {3} else if selected {2} else {1};
                case!(apple_text_create_styled,path,present,len,product,selected,canvas);
            }
        }
    }
    for (space,white) in [Normal,Nowrap,Pre,PreLine,PreWrap].into_iter().enumerate(){
        for width in [Definite(-0.),Definite(0.),Definite(-1.),Definite(80.),Definite(f32::INFINITY),MinContent,MaxContent] {
            let (tag,bits)=match width {Definite(w)=>(0,w.to_bits()),MinContent=>(1,0),MaxContent=>(2,0)};
            let out:f32=match width {'''+offer+'''};
            case!(apple_text_offer,out.to_bits(),tag,bits,space);
        }
    }
    let mut seed=0x5eedu32;
    for _ in 0..64 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let white=Normal;
        let width=Definite(f32::from_bits(seed));
        let out:f32=match width {'''+offer+'''};
        case!(apple_text_offer,out.to_bits(),0,seed,0);
    }
    let mut arena=Vec::new();
    for word in ["small","","large","wght=900","café","例","🧭"] {
        let start=arena.len();
        let (off,n)=bytes(&mut arena,word);
        case!(apple_text_span,(off as u64)|((n as u64)<<32),start,word.len());
    }
    for flags in [0,126,125,123,119,111,95,63,127] {
        for bytes in [0,255,256,257] {
            let ok=flags&1!=0 && !('''+cond+''');
            case!(apple_text_label,ok,bytes,flags);
        }
    }
    for ways in [0,7,8] {
        for (w,h,b) in [(1.,2.,3.),(f32::INFINITY,1.,1.),(1.,f32::NEG_INFINITY,1.),(1.,2.,f32::NAN),(-1.,-2.,-3.)]{
            let answer=Metrics{width:w,height:h,baseline:b};
            let action=if answer.width.is_finite()'''+finite+''' { if ways==WAYS {2} else {1} } else {0};
            case!(apple_text_store,action,w.to_bits(),h.to_bits(),b.to_bits(),ways);
        }
    }
    for count in [0u32,1,2,11,12,13,1999,2000,2001,4999,5000,5001,u32::MAX]{
        let bench='''+clamp[0]+'''
        let prep='''+clamp[1]+'''
        case!(apple_text_budget,bench,count,false);
        case!(apple_text_budget,prep,count,true);
    }
    for v in [0xff9af638,0x7f800001,0x7fc00000,0x7f800000,0xff800000,1,0x80000000,0x43480001] {
        for y in [300.0f32,301.0] {
            case!(apple_text_visible,visible(y,10.,0.,f32::from_bits(v)),y.to_bits(),10f32.to_bits(),0u32,v);
        }
    }
    for s in [0f32,200.,-100.] {
        for v in [0f32,200.,240.] {
            for y in [-11f32,-10.,0.,89.,90.,91.,300.,301.,340.,341.,500.,501.,540.,541.] {
                case!(apple_text_visible,visible(y,10.,s,v),y.to_bits(),10f32.to_bits(),s.to_bits(),v.to_bits());
            }
        }
    }
}
'''

faults=[
    ('windows and lists','windows or lists','apple_text_for_plan'),
    ('bytes==0','bytes==1','apple_text_create_styled'),
    ('return 2147483648','return 0','apple_text_offer'),
    ('as_u64(size)<<32','as_u64(size)<<31','apple_text_span'),
    ('bytes<=256','bytes<256','apple_text_label'),
    ('ways==8','ways==7','apple_text_store'),
    ('count>5000','count>5001','apple_text_budget'),
    ('<low: return 0','<=low: return 0','apple_text_visible')]

paths=['src/text.rs','src/mac_text.rs','src/tier2_text.rs']
def install(tree):
    import os
    dest=Path(os.environ['CARGO_TARGET_DIR'])/'apple-unit-text'
    adapter=Path(__file__).resolve().parent/'adapter'
    with (tree/'src/lib.rs').open('a') as f:
        for name in ['styled','bucket','fonts','flow']:
            print(f'#[allow(dead_code,unused_imports)] #[path="{dest}/{name}abi/{name}.rs"] mod {name}_k;',file=f)
        print(f'#[allow(dead_code,unused_imports)] #[path="{dest}/tierabi/tier.rs"] mod tier_k;',file=f)
    build=tree/'build.rs'
    build.write_text(build.read_text().rsplit('}',1)[0]+
        'println!("cargo:rustc-link-lib=static=fonts");println!("cargo:rustc-link-lib=static=flow");println!("cargo:rustc-link-lib=static=styled");println!("cargo:rustc-link-lib=static=bucket");println!("cargo:rustc-link-lib=static=appletexttier");}\n')
    p=tree/paths[0]
    s=p.read_text()
    a=s.index('fn bytes(')
    b=s.index('#[cfg(not(exact_core_product))]\nimpl Session')
    canvas="""
        #[cfg(exact_apple_canvas)]
        let width=if action==2 {
            let unwrapped=unsafe { *loan.as_ptr().add(1).cast::<MeasureParagraph>() };
            min_content::width(r,runs,&arena,|parts,bytes| {
                min_content::advance(self.0,parts,&unwrapped,bytes)
            })
        } else {width};
        #[cfg(exact_apple_canvas)]
        if action==3 || width.is_nan() {
            assert!(call.finish(0,-1).unwrap());
            return unsafe { *result.as_ptr().cast::<Metrics>() };
        }"""
    s=s[:a]+'use exact_schema::{TextStyle, Paragraph, AxisOffer};\n'+(adapter/'input.rs').read_text()+(adapter/'styled.rs').read_text().replace('// CANVAS',canvas)+s[b:]
    s=s.replace('if bytes.is_null() || len == 0 {','if crate::k_text::apple_text_create_styled(!bytes.is_null(),len as u64,cfg!(exact_core_product),true,cfg!(exact_apple_canvas)).unwrap()==0 {')
    p.write_text(s.replace('MeasureRun, ResolvedStyle','MeasureRun'))
    p=tree/paths[1]
    s=p.read_text().replace('use std::collections::VecDeque;', '')
    s=s[:s.index('    if const { super::LINKS')]+"""    let windows=const { super::LINKS.selection() & exact_core_plan::WINDOWS != 0 };
    if !crate::k_text::apple_text_for_plan(windows,windows && crate::plan_has_list(plan)).unwrap() {
        return platform;
    }
    cached(platform)
}

"""+s[s.index('fn cached('):]
    p.write_text(s[:s.index('fn cached(')]+(adapter/'mac.rs').read_text()+s[s.index('#[cfg(test)]'):])
    p=tree/paths[2]
    s=p.read_text().replace('(count as usize).clamp(12, 2000)','crate::k_text::apple_text_budget(count,false).unwrap() as usize').replace('(count as usize).clamp(1, 5000)','crate::k_text::apple_text_budget(count,true).unwrap() as usize')
    import runpy
    p.write_text(runpy.run_path(str(adapter/'tier.py'))['install'](s))

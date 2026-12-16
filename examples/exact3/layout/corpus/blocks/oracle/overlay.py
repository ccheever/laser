from pathlib import Path
import runpy
from matrix import install_group, SRC

plan=runpy.run_path('blocks/oracle/domains.py')['plan']

def custom(m,s,record,native):
    if m=='calculated_width':
        if record:
            return s+'\npub(crate) fn offset(n:&str)->i32 {special_offset(n).raw()}\n'
        s=s[:s.index('fn special_offset(')]+'''fn special_offset(name:&str)->LayoutUnit{
        let raw=crate::lc::lc_blocks_displacement(name.as_bytes()).unwrap();
        if raw==i32::MIN {panic!("unknown displacement {name}")}
        LayoutUnit::from_raw(raw)
        }
        '''
    if m=='writing_mode':
        if record:
            s=s.replace('boxes[index].push', '''println!("{}",serde_json::json!(["mode",seed,boxes.len(),index,mode==WritingMode::SidewaysLr]));
                boxes[index].push''')
        else:
            a=s.index('let index = (seed.wrapping_mul')
            b=s.index('boxes[index].push',a)
            s=s[:a]+'''let slot=crate::lc::lc_blocks_vertical(seed,boxes.len() as u32).unwrap();
                assert!(slot>=0);
                let index=(slot/2) as usize;
                let mode=if slot%2==0 {WritingMode::SidewaysRl} else {WritingMode::SidewaysLr};
                '''+s[b:]
    if m in ('viewport_direction','margins'):
        which=int(m=='margins')
        if record:
            if which:
                old=(SRC/'controls/margins.rs').read_text()
                for label in ('controls','scroll_controls'):
                    a=old.index('fn '+label+'(')
                    b=old.index('\n}',a)+2
                    s+='\n'+old[a:b].replace('fn '+label+'(', 'fn original_'+label+'(',1)+'\n'
                s+="""
pub(super) fn margin_names(){
    for (scroll,cases) in [(false, original_controls()), (true, original_scroll_controls())] {
        for (i,(name,node)) in cases.into_iter().enumerate(){
            let mut v=vec![]; crate::ordered(&node,0,&mut v);
            println!("{}",serde_json::json!(["margin_case",scroll,i,name,v]));
        }
    }
}
"""
            if not which:
                old=(SRC/'controls/viewport_direction.rs').read_text()
                original=old[old.index('fn controls('):old.index('#[test]')].replace('fn controls(', 'fn original_controls(')
                s+='\n'+original+"""
pub(super) fn viewport_names(){
    for (i,(name,node)) in original_controls().into_iter().enumerate(){
        let mut v=vec![]; crate::ordered(&node,0,&mut v);
        println!("{}",serde_json::json!(["viewport_case",i,name,v]));
    }
}
"""
            return s+f'''\npub(super) fn trees(){{for (i,(_,node)) in controls().into_iter().enumerate(){{
                let mut v=vec![];crate::ordered(&node,0,&mut v);
                println!("{{}}",serde_json::json!(["tree",{which},i,v]));
            }}}}\n'''
        if which:
            for label,flag,key,family in [('controls','false','minimum','FAMILY'),('scroll_controls','true','scroll','SCROLL')]:
                a=s.index('{',s.index('fn '+label+'('))
                b=s.index('\n}',a)
                guard=f"""
    if crate::skip("{key}") {{return vec![];}}
    let mut family=[0u8;40];
    let size=crate::lc::lc_blocks_margin_family(scroll,&mut family).unwrap();
    assert_eq!(&family[..size as usize],{family}.as_bytes());
""" if native else ""
                s=s[:a+1]+f'\n    let scroll={flag};'+guard+Path('blocks/oracle/margins.rs').read_text()+s[b:]
        else:
            a=s.index('{',s.index('fn controls('))
            b=s.index('\n}',a)
            guard="""
    if crate::skip("viewport") {return vec![];}
    let mut family=[0u8;40];
    let size=crate::lc::lc_blocks_viewport_family(&mut family).unwrap();
    assert_eq!(&family[..size as usize],FAMILY.as_bytes());
    """ if native else ""
            s=s[:a+1]+guard+Path("blocks/oracle/viewport.rs").read_text()+s[b:]
    return s

def install(src,original):
    path=src/'lc_generator.rs'
    path.write_text(path.read_text().replace('\nfn read(row:', '\npub(crate) fn read(row:'))
    install_group(src,original,'blocks',plan,custom)

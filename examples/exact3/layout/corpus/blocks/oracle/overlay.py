from pathlib import Path
import runpy
from matrix import install_group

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
            return s+f'''\npub(super) fn trees(){{for (i,(_,node)) in controls().into_iter().enumerate(){{
                let mut v=vec![];crate::ordered(&node,0,&mut v);
                println!("{{}}",serde_json::json!(["tree",{which},i,v]));
            }}}}\n'''
        if which:
            a=s.index('    for height in [0u16')
            b=s.index('    cases\n}',a)
            s=s[:a]+'''    let mut row=[0;4];
    while crate::lc::lc_blocks_minimum(cases.len() as u32,&mut row).unwrap(){
        let [height,minimum,margin,border]=row;
        let mut tape=[0;128];
        let n=crate::lc::lc_blocks_margin_tree(cases.len() as u32,&mut tape).unwrap();
        let root=crate::lc_generator::read(&tape[..usize::try_from(n).unwrap()],&mut 0);
        cases.push((format!("{height}u child {minimum}u minimum {margin}px margin {border}px border"),root));
    }
'''+s[b:]
        else:
            a=s.index('let mut absolute =')
            b=s.index('cases.push((format!',a)
            s=s[:a]+'''let mut tape=[0;128];
                    let n=crate::lc::lc_blocks_viewport_tree(cases.len() as u32,&mut tape).unwrap();
                    let root=crate::lc_generator::read(&tape[..usize::try_from(n).unwrap()],&mut 0);
                    '''+s[b:]
    return s

def install(src,original):
    path=src/'lc_generator.rs'
    path.write_text(path.read_text().replace('\nfn read(row:', '\npub(crate) fn read(row:'))
    install_group(src,original,'blocks',plan,custom)

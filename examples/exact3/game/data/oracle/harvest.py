"""Expose original fixtures to the separate Rust vector writer in scratch."""
from pathlib import Path
import os
root=Path(os.environ['RUST_TREE'])/'game/data/tests'
scratch=Path(os.environ['S'])
for name in ['slots','nested','ambiguous_shapes','hash','text','byte_list','skip','index','migration/work']:
    src=(root/(name+'.rs')).read_text().replace('//!','//').replace('#![cfg(debug_assertions)]','')
    if name=='migration/work':
        src=src.replace('use super::*;','use exact_game_data::*;').replace('crate::Field','Field')
    if name=='slots':
        # Capture the actual shell inputs, including the private Holder value.
        src=src.replace('let wire = wire.unwrap_or_else', '''super::slot::<O,N>(value, fault, wire.is_some());
    let wire = wire.unwrap_or_else''')
        src=src.replace('fn loose(fault: CodecFault)', 'fn loose(fault: CodecFault, pos: &mut usize)')
        src=src.replace('    let mut c = Cursor::default();', '    let result=(||{let mut c = Cursor::default();')
        src=src.replace('    Ok(value)\n}', '    Ok(value)})(); *pos=r.position(); result\n}')
        src=src.replace('fn accept(', 'pub fn accept(')
        src+='''pub fn extra(){
          super::slot::<_,saved::Gauge>(&GAUGE,CodecFault::None,false);
          for fault in [CodecFault::None,CodecFault::IgnoreMissing]{
            let mut pos=0; let v=loose(fault, &mut pos);
            super::loose_vector(fault,v,pos);
          }
        }'''
    if name=='nested':
        src+='''pub fn capture(){
            for fault in [CodecFault::None,CodecFault::DecodeToSkip]{
                super::slot::<O3,N3>(&old3(),fault,false);
                super::slot::<O24,N24>(&old24(),fault,false);
            }
        }'''
        src=src.replace('static READS:', 'pub static READS:')
    if name=='ambiguous_shapes':
        src=src.replace('fn duplicate()', 'pub fn duplicate()')
    if name=='text':
        src=src.replace('    lists\n        .into_iter()', '    for row in lists{super::join(row); }\n    lists\n        .into_iter()')
        src+='pub fn capture(){assert!(first_join_difference(text).is_none());}'
        src=src.replace('fn numbers()', 'pub fn numbers()').replace('const CASES:', 'pub const CASES:')
    if name=='hash':
        src=src.replace('fn noise(', 'pub fn noise(').replace('const SIP_', 'pub const SIP_')
    if name=='byte_list':
        src=src.replace('fn list(', 'pub fn list(')
    if name=='skip':
        src=src.replace('fn bounded(', 'pub fn bounded(')
    if name=='index':
        src=src.replace('let inserted = index.put(key);','super::index_row(0,key); let inserted = index.put(key);')
        src=src.replace('let moves = index.moves();','super::index_row(0,key); let moves = index.moves();')
        src=src.replace('if !index.take(key)', 'super::index_row(1,key); if !index.take(key)').replace('if !index.take(40)', 'super::index_row(1,40); if !index.take(40)')
        for method in ['shared_sort_by_with','shared_sort_by_key_with']:
            head='    '+method+'(&mut values,'
            assert src.count(head)==1
            src=src.replace(head,'    let before=values;\n'+head)
        src=src.replace('    let expected = [(', '    super::sort_row(&before,&values,fault==SortFault::ReverseEqual);\n    let expected = [(')
        src+='''pub fn capture(){
            exhaustion_law(bounded(IndexFault::None)[0].as_mut()).unwrap();
            for fault in [SortFault::None,SortFault::ReverseEqual] {
                let _=sort_law(fault);
                let _=sort_key_law(fault);
            }
        }'''
    (scratch/(name.replace('/','_')+'.rs')).write_text(src)

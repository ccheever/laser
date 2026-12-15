"""Compile the pin's own constructors and inline fixture setup into vectors.rs."""
import os
from pathlib import Path
tests=Path(os.environ['R'])/'tests'
def capture(name,first,after):
    src=(tests/(name+'.rs')).read_text()
    start=src.index(first)
    return src[start:src.index(after,start)]
multi=capture('compressed_model_picture','    use exact_game_asset::catalogue::Variant;', '    // Unprojected Catalogue')
multi=multi.replace("    use exact_game_asset::model_picture::EncodingSet;", "")
pictures=capture('arrival','const SIDE:', '/// Layers as a producer')
kept=capture('kept','const SIDE:', '/// Arrival with the picture')
Path(os.environ['S'],'harvest.rs').write_text('''
fn multi_fixture()->Vec<u8>{
'''+multi+'''
    multi
}
#[allow(dead_code)]
mod actual_arrival {
 use super::*;
 use record::Cut;
'''+pictures+'''
 pub fn emit(){
    let (cat,records)=pictures(4);
    check_bytes(3,&cat);
    for (_,wire) in records{check_bytes(1,&wire);}
 }
}
mod actual_kept {
 use super::*;
 use record::Cut;
'''+kept+'''
 pub fn emit(){
    for n in [1,2,8]{
        let (cat,(_,wire))=kept(n);
        check_bytes(3,&cat);
        check_bytes(1,&wire);
    }
 }
}
''')

import json
for name,sub in [('hostile','common/hostile.rs'),('models','models/mod.rs'),('motion_counts','common/motion_counts.rs')]:
    Path(os.environ['S'],name+'.rs').write_text(
        f'#[allow(dead_code)] #[path = {json.dumps(str(tests/sub))}] mod {name};\n')

from pathlib import Path
import shutil

def overlay(src):
    here = Path(__file__).parent
    stdio = src/'stdio.rs'
    stdio.write_text(stdio.read_text().split('/// Standard RFC 4648 base64 encoder')[0]
                     + (here/'codec.rs').read_text())
    shutil.copy(here/'looks.rs',src/'actionability.rs')
    shutil.copy(here/'gestures.rs',src/'gestures.rs')
    f=src/'session/input.rs'
    code=f.read_text()
    start=code.index('        let gid',code.index('    pub fn drag_leased('))
    end=code.index('    pub fn message(',start)
    code=code[:start]+'''        self.flick_leased(player,view,from_px,to_px,steps,true,view_size_px,scale,gesture_id)
    }

'''+code[end:]
    f.write_text(code[:code.index('    if !x_px.is_finite()')]+'''
    let kind=match phase {
        PointerPhase::Down=>0, PointerPhase::Move=>1, PointerPhase::Up=>2, PointerPhase::Cancel=>3
    };
    let point=[x_px,y_px];
    let mut events=crate::gestures::plan(kind,Player(0),view,point,point,0,0,false,view_size_px,scale,Tick(0),0)?;
    let InputKind::Pointer(ptr)=events.pop().unwrap().kind else {unreachable!()};
    Ok(ptr)
}
''')
    f=src/'json/parse.rs'
    code=f.read_text()
    f.write_text(code[:code.index("pub(super) struct Parser")]+(here/'parse.rs').read_text()
                 +code[code.index("pub(super) fn parse_point"):])
    f=src/'json/encode.rs'
    f.write_text(f.read_text().split('pub(super) fn quote(')[0]+'''
pub(super) fn quote(s:&str)->String{
    let mut dst=vec![0;6*s.len()+2];
    let n=pt::pt_quote(s.as_bytes(),&mut dst).unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    String::from_utf8(dst).unwrap()
}
pub(super) fn hex_encode(s:&[u8])->String{
    let mut dst=vec![0;2*s.len()];
    assert_eq!(pt::base_hex(s,&mut dst).unwrap() as usize,dst.len());
    String::from_utf8(dst).unwrap()
}
''')

"""Compare real overlaid call sites to Rust, then inject complete and partial fallbacks."""
import re
from pathlib import Path

def check(run,work,tree,src):
    def method(text,name,indent='    '):
        return re.search('^'+indent+r'(?:pub\(crate\) )?fn '+name+r'\(.*?^'+indent+'}',text,re.S|re.M)[0]
    original=tree/'game/2d/src'
    sort=(src/'sort.rs').read_text()
    hud=(src/'hud.rs').read_text()
    rust_hud=(original/'hud.rs').read_text()
    live=method(sort,'rekey_y','')
    head,body=live.split('{',1)
    # Reuse the pinned formula via the original module, including its panic path.
    assert '(key: u64, y: f32)' in head
    code=Path(__file__).with_suffix('.rs').read_text()
    for name,impl in [('live',live),('removed',head+'{ crate::reference::rekey_y(key,y) }'),
                      ('partial',head+'{ if y>=0.0 {return crate::reference::rekey_y(key,y)} '+body)]:
        code+='\nmod '+name+' {\n'+sort.replace(live,impl)+'\n}\n'
    (work/'bands.rs').write_bytes((src/'bands.rs').read_bytes())
    (work/'reference_sort.rs').write_bytes((original/'sort.rs').read_bytes())
    for name,rect,clip in [('Live',hud,hud),('Fallback',hud,rust_hud),('Rust',rust_hud,rust_hud)]:
        code+='\nstruct '+name+'; impl '+name+' {\n'+method(rect,'validate_rect')+'\n'+method(clip,'validate_clip')+'\n}\n'
    # Use the actual public method and a seeded version that calls K
    # but returns the Rust calculation. Keep the original enum order.
    variants=rust_hud.split('pub enum HudAnchor {',1)[1].split('}',1)[0]
    names=[v.strip() for v in variants.split(',') if v.strip()]
    def place(source):
        return re.search(r'^    pub fn place\(self, view_size: Size,.*?^    }',source,re.M|re.S)[0]
    original=place(rust_hud)
    method=place(hud)
    fallback=method[:method.index('.unwrap();')+len('.unwrap();')]+'\n        let _ = v;'+original.split('{',1)[1]
    for module,body in [('anchor',method),('discard',fallback),('control',original)]:
        code+='\nmod '+module+' { use super::*; #[derive(Clone,Copy)] pub enum HudAnchor {'+variants+'}\n'
        code+='impl HudAnchor {\n'+body+'\n}\npub const ALL:[HudAnchor;'+str(len(names))+']=['
        code+=','.join('HudAnchor::'+v for v in names)+']; }\n'
    (work/'negative.rs').write_text(code)
    run('rustc','--edition=2021','--cfg','probe','-O','negative.rs','-Lnative=.','-lstatic=g2','-o','negative')
    totals=list(map(int,run('./negative').split()))
    assert len(totals)==9 and min(totals)>0
    return dict(zip(['rekey_calls','hud_calls','removed_rejected','nonnegative_rejected','clip_rejected',
                     'anchor_calls','discard_rejected','rekey_result','validation_result'],totals))

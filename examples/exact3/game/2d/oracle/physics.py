"""Pull private code fragments and input lists from the pinned sources."""
import re
def fragments(crate):
    def block(name,a,b):
        s=(crate/'src'/f'{name}.rs').read_text()
        i=s.index(a)
        return s[i:s.index(b,i)]
    budgets=re.search(r'for budget in (\[[0-9, ]+\])',(crate/'tests/particle_admission.rs').read_text())[1]
    pixels=re.findall(r'\.parallax\((-?\d+), (-?[\d.]+)\)',(crate/'tests/pixel_art.rs').read_text())
    return '''
fn budget_cases()->[u32;3]{'''+budgets+'''}
fn factors()->Vec<(i16,f32)>{vec!['''+','.join('('+l+','+x+')' for l,x in pixels)+''']}
fn spend(mut remaining:u32,mut rings:u32,mut fits:bool,slots:u32,entries:u32)->[u32;3]{
'''+block('particles','fits &= slots','for held in &mut scope.rows[at..end]')+'''
[remaining,rings,fits as u32]}
fn generation(a:exact_game_fx::Generation,look:&exact_game_fx::Generation)->bool{
'''+block('particles','self.look.effect ==','    }').replace('self.look','a')+'''
}
fn entries(blocked:bool,history:Option<Capacity>)->u32{
'''+block('particles','self.history\n','    }').replace('self.','')+'''
}
fn clock(tick:exact_game_fx::Tick,phase:f32)->exact_game_fx::Time{
use exact_game_fx::{Time,Tick};
'''+block('particle_report','let time = Time','out.each_many')+'''
time}
fn arrival(mut payload:late::PicturePayload,pivot:Vec2,uv:[f32;4],sample:[u8;4])->[u8;48]{
'''+block('late','for (at, value) in [pivot','out.update_payload')+'''
payload.bytes}
fn cutout(enabled:bool,rgba:&[u8])->bool{
'''+block('lib','CUTOUT && self.atlas.rgba',';').replace('CUTOUT','enabled').replace('self.atlas.rgba','rgba')+'''
}
fn fault(debug:bool,faults:u32,fault:u32)->bool{
'''+block('lib','cfg!(debug_assertions) && (faults','\n}').replace('cfg!(debug_assertions)','debug')+'''
}
'''

def record_fragments(crate):
    n=(crate/'src/numbers.rs').read_text()
    s=(crate/'src/sync.rs').read_text()
    def pull(text,a,b):
        i=text.index(a)
        return text[i:text.index(b,i)]
    order=pull(s,'let (eff_layer','\n    }').replace('has_fault','enabled')
    same=pull(s,'let same =','if !same').replace('style.sort','key').replace('cache.get(id)','stored.get(id)')
    pos=pull(n,'let part = PART_NUMBER_BASE','state.put_glyph').replace('state.fault(Fault2d::GlyphsFromLeft)','left').replace('glyphs.len()','count').replace('state.debug.number_metrics','metrics').replace('#[cfg(debug_assertions)]','')
    return '''
fn order_probe(blend:Blend,layer:i16,order:Order,y:f32,faults:u32)->u64{
let enabled=|f:u32,x:Fault2d| f&(1<<x as u32)!=0;
'''+order+'''
}
struct Old{sort:u64,words:[u32;2],payload:Option<usize>}
fn reuse_probe(rewrite:bool,existing:Option<Old>,key:u64,words:[u32;2],stored:&[[u8;48]],bytes:[u8;48])->bool{
'''+same+'''same}
fn hash_probe(bytes:&[u8])->u64{bytes.iter().'''+pull(s,'fold(0,','\n    }')+'''}
fn digit_probe(number:Number,glyph_idx:u8,i:usize,count:usize,left:bool,metrics:bool,advance:f32)->Vec<u32>{
let mut glyph=font::builtin_glyph('0').unwrap();
glyph.advance=advance;
let col=i as u32;
let scale=if metrics{number.size/GLYPH_SIZE[1] as f32}else{number.size/font::LINE_HEIGHT};
'''+pull(n,'let (gw, gh)','let style =')+pos+'''
vec![part,gw.to_bits(),gh.to_bits(),u0.to_bits(),u1.to_bits(),at.x.to_bits(),at.y.to_bits()]}
'''

def clip_fragments(crate):
    h=(crate/'src/hud.rs').read_text()
    methods=h[h.index('    fn acquire_clip('):h.index('    fn upsert_record(')]
    sample=re.search(r'let clip_b = (\[.*?\]);',(crate/'tests/screen_hud.rs').read_text())[1]
    return "impl Clips {"+methods.replace("Records<'_>","MockRecords")+"}\nfn fixture_clip()->[f32;4]{"+sample+"}\n"

def generation_fragments(crate,oracle):
    s=(crate/'src/particles.rs').read_text()
    record=s[s.index('if fresh\n'):s.index('out.set(',s.index('if fresh\n'))].split('{')[0][3:]
    write=s.split('if fresh || previous')[1].split('{')[0]
    return """
use exact_game_fx::{Generation,Tick};
fn stock_update(fresh:bool,record:Option<Old>,words:[u32;2],sort:u64,by_y:bool)->bool{
"""+record.replace('look.order_y','by_y')+"""
}
fn stock_write(fresh:bool,previous:[[u8;48];1],at:usize,bytes:[u8;48])->bool{
fresh || previous"""+write+"""
}
"""+(oracle/'adapter/generation.rs').read_text().split('fn particle_bytes')[0]+(oracle/'generation.rs').read_text()

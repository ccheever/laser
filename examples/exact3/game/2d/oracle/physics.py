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
impl CameraProbe {
'''+block('pixel','fn write_view(view:', '\n}\n\nimpl Kind2d').replace('ViewMath','CameraProbe').replace('#[cfg(debug_assertions)]','')+'''
}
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

def example_fragments(crate):
    e=crate/'examples'
    raw=(e/'text_layout_hash_wasm.rs').read_text()
    native=(e/'text_layout_hash.rs').read_text()
    prefix=[]
    for index,(name,value) in enumerate([('lantern_sparks','packet'),('particles','packet'),('layered','out')]):
        t=(e/(name+'_wasm.rs')).read_text()
        p=t[t.index(f'let mut {value} = (bytes.len()'):t.index('Box::leak')]
        prefix.append(f'fn packet{index}(bytes:Vec<u8>)->Vec<u8>{{'+p+value+'}')
    return raw[raw.index('pub extern'):]+ '\n'+native.replace('fn main()', 'fn line()->String').replace('println!','format!').replace(');',')')+'\n'+'\n'.join(prefix)

def hud_fragments(crate):
    h=(crate/'src/hud.rs').read_text()
    literal=re.search(r'HudText::new\(("[^"]+")',(crate/'tests/screen_hud.rs').read_text())[1]
    metrics=h[h.index('let unit = size'):h.index('let sort =',h.index('let unit = size'))]
    layout=h[h.index('let mut count = 0u32;'):h.index('if count < old.0',h.index('let mut count = 0u32;'))]
    body=metrics+re.sub(r'Self::upsert_record\(.*?\);','all.extend(bytes);',layout)
    return '''
pub(super) fn layout_checks(){
    let position=Vec2::new(3.5,11.);
    let size=14.0;
    for text in ['''+literal+''',"","\\n"," A  B","λé\\n?","  hi\\n\\n     y","a\\n ","~\\x7f\\u{80}",&"z".repeat(257)]{
        for alignment in [Alignment::Start,Alignment::Center,Alignment::End]{
            let mut all=Vec::<u8>::new();
'''+body+'''
            let hash=all.iter().fold(0u64,|h,c|(h^u64::from(*c)).wrapping_mul(0x100000001b3));
            let mut w=vec![alignment as u32,u32::try_from(text.len()).unwrap(),count,hash as u32,(hash>>32) as u32];
            let mut bytes=text.as_bytes().to_vec();
            bytes.extend([0;3]);
            w.extend(bytes.chunks_exact(4).map(|b|u32::from_le_bytes(b.try_into().unwrap())));
            crate::row("hudlayout",&w);
        }
    }
}
'''

def projection_fragments(crate):
    r=(crate/'src/report.rs').read_text().split('pub(super) fn place_one<')[1]
    loop=r[r.index('let mut rect'):r.index('Some(Placed::new')]
    loop=loop.replace('view.project(posed.pose.transform(Vec3::new(lx, ly, 0.0)))?', 'project(lx,ly)').replace('view.project(posed.pose.transform(center))?', 'project(center.x,center.y)')
    assert 'view.project' not in loop
    return '''
fn projection_cases(){
    for points in std::hint::black_box([
        [[0.0f32,0.0],[-0.0,-0.0],[1.0,1.0],[0.0,1.0],[0.5,0.5]],
        [[-0.0,-0.0],[0.0,0.0],[-1.0,-1.0],[-1.0,-0.0],[-0.5,-0.5]],
        [[0.0,-0.0],[-0.0,0.0],[0.0,-0.0],[0.0,-0.0],[0.0,0.0]],
        [[16777216.0,0.5],[0.0,0.0],[-0.0,f32::INFINITY],[1.0,1.0],[0.5,0.5]],
        [[-0.0,-0.0];5],[[0.0,0.0];5],
        [[f32::NAN,1.0],[1.0,f32::NAN],[0.0,0.0],[2.0,2.0],[1.0,1.0]],
    ]){
        let [x0,y0,x1,y1]=[0.0f32,0.0,1.0,1.0];
        let mut it=points.iter();
        let mut project=|_:f32,_:f32|{let &[x,y]=it.next().unwrap();[x,y,0.5f32]};
''' + loop + '''
        let mut w=points.into_iter().flatten().map(f32::to_bits).collect::<Vec<_>>();
        w.extend(rect.map(f32::to_bits));
        w.push(depth.to_bits());
        w.push(u32::from(last_zero()));
        row("zeroproj",&w);
    }
    for bounds in [[-4.0f32, -2.0, 7.0, 13.5],[9.5,10.25,-1.125,-11.0],[1.0;4]]{
        let [x0,y0,x1,y1]=bounds;
        let mut w=bounds.map(f32::to_bits).to_vec();
        let mut project=|x:f32,y:f32|{w.extend([x.to_bits(),y.to_bits()]); [y,x,x-y]};
''' + loop + '''
        w.extend(rect.map(f32::to_bits));
        w.push(depth.to_bits());
        row("project",&w);
    }
}
'''

def particle_quad_fragments(crate):
    r=(crate/'src/particle_report.rs').read_text().split('fn placed(')[1]
    body=r[r.index('let speed'):r.index('let [x, y, _] = view.project')]
    body=body.replace('let mut rect = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];','')
    return '''
fn quad_cases(){
    use exact_game_core::math::{sin_cos,atan2};
    struct Input{velocity:Vec3,position:Vec3,spin:f32,stretch:f32,size:f32}
    let mut seed=33811;
    for i in 0..48{
        let mut sample=|| (random(&mut seed) as i32 as f32)*0.000000004;
        let p=[sample(),sample(),if i==0 {0.0}else{sample()},if i<2 {0.0}else{sample()},
               match i {0=>0.0,1=>f32::MAX,2=>f32::from_bits(0x4dc90fdb),_=>sample()},
               if i==0 {1.0}else{sample()},sample().abs(),sample(),sample()];
        let particle=Input{position:Vec3::new(p[0],p[1],0.0),velocity:Vec3::new(p[2],p[3],0.0),
                           spin:p[4],stretch:p[5],size:p[6]};
        let pivot=[p[7],p[8]];
        let mut words=p.map(f32::to_bits).to_vec();
''' + body + '''
            words.extend([corner.x.to_bits(),corner.y.to_bits()]);
        }
        words.extend([p[0].to_bits(),p[1].to_bits()]);
        row("spark",&words);
    }
}
'''

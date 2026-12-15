"""Collect the private hooks from the pinned crate without changing test inputs."""
from pathlib import Path
import shutil
base=Path('sky/oracle').resolve()
vectors={'patches':(48,260),'bounce':(8,0),'lists':(2,16),'cloud':(96,176),'cloud_text':(3,0),'cloud_source':(1,0),'eibl':(42,0),'ibl':(1,0),'lighting':(5,208)}

def harvest(run,work,src,flags,update):
    raw=(src/'bounce.rs').read_text()
    head=raw[raw.index('#[derive'):raw.index('components!')]
    enc=raw[raw.index('impl DiffuseBounce {'):raw.index('pub(crate) trait Bouncing')]
    text=raw[raw.index('fn add_bounce('):raw.index('#[cfg(test)]')]
    (work/'bounce_body.rs').write_text(head+enc+text)
    shutil.copy(base/'observe.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'observe.rs','-o','observe')
    run('./observe')
    raw=(src/'cloud_shadow.rs').read_text()
    fields=raw[raw.index('#[derive'):raw.index('/// Single-source')]
    const=raw[raw.index('pub const CLOUD_SHADOW_WGSL: &str = r#'):raw.index('#[derive(Default)]')]
    predicate=raw.split('let moving = self.held.as_ref().is_some_and(|(_, c)| {',1)[1].split('});',1)[0]
    shader=raw[raw.index('text.push_str(CLOUD_SHADOW_WGSL)'):raw.index('    pub(crate) fn sync(')]
    pack=raw[raw.index('fn encode('):]
    (work/'cloud_body.rs').write_text(fields+const+pack+'\nfn moving(c:&CloudShadow)->bool{'+predicate+'}\nfn text(text:&mut String,index:u32){'+shader)
    shutil.copy(base/'cloud.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'cloud.rs','-o','cloud')
    run('./cloud')
    raw=(src/'ibl.rs').read_text()
    tests=(src.parent/'tests/ibl_and_surface_fx.rs').read_text()
    cases=tests[tests.index('fn eibl_bytes('):tests.index('fn unit_quad(')]
    cases+=tests[tests.index('fn environment_map_round_trips'):tests.index('    // Directly constructed')]+'}\n'
    cases=cases.replace('#[test]','').replace('EnvironmentMap::from_bytes(', 'observe(')
    cases+=raw[raw.index('fn encode('):]
    cases+=raw[raw.index('const WGSL:'):raw.index('/// Precomputed')]
    cases+='fn insert(text:&mut String,index:u32){'+raw[raw.index('text.push_str(&format!'):raw.index('\n}',raw.index('text.push_str(&format!'))]
    (work/'ibl_cases.rs').write_text(cases)
    for name in ['text.rs','ibl.wgsl']:shutil.copy(src/name,work)
    shutil.copy(base/'ibl.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'ibl.rs','-o','ibl')
    run('./ibl')
    shutil.copy(base/'lighting.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'lighting.rs','-o','lighting')
    run('./lighting')
    for name,(n,size) in vectors.items():
        data=(work/(name+'.bin')).read_bytes()
        if size:assert len(data)==n*size,(name,len(data))
        p=base/(name+'.hex')
        if update:p.write_text(''.join(data[i:i+64].hex()+'\n' for i in range(0,len(data),64)))
        assert data==bytes.fromhex(p.read_text()),'lighting drift in '+name

def cases(info,literal):
    info['vectors']={}
    code=''
    for name,(n,size) in vectors.items():
        data=bytes.fromhex((base/(name+'.hex')).read_text())
        if size:assert len(data)==n*size
        code+=literal('G3_SKY_'+name.upper(),data)
        info['vectors'][name]=n
    return code+'\n'+(base/'replay.lsrk').read_text()

mutations=[]
mutations += [
 ('gd_fnv1a(b"exact-game-3d::exact_game_3d::bounce")','gd_fnv1a(b"exact-game-3d::exact_game_3d::bounces")'),
 ('gd_fnv1a(b"DiffuseBounce")','gd_fnv1a(b"DiffuseBouncy")'),
 ('g3_values_name(name: b"DiffuseBounce"','g3_values_name(name: b"diffuseBounce"'),
 ('words[i]=p.x','words[i]=p.z'),
 ('words[i+1]=p.y','words[i+1]=p.x'),
 ('words[i+2]=p.z','words[i+2]=p.y'),
 ('words[i+3]=p.half_x','words[i+3]=p.half_z'),
 ('words[i+4]=p.red','words[i+4]=p.blue'),
 ('words[i+5]=p.green','words[i+5]=p.red'),
 ('words[i+6]=p.blue','words[i+6]=p.green'),
 ('words[i+7]=p.half_z','words[i+7]=p.half_x'),
 ('v>0x7f800000 and v!=0x80000000','v>=0x7f800000 and v!=0x80000000'),
 ('v>0x7f800000 and v!=0x80000000','v>0x7f800000'),
 ('not g3_values_finite(words[i+j])','g3_values_finite(words[i+j])'),
 ('light.patch_first>patches.len/8-4','light.patch_first>=patches.len/8-4'),
 ('(light.patch_first+j)*8','(light.patch_first+j)*7'),
 ('let err=g3_bounce_patch(p:, i: j*8','let err=g3_bounce_patch(p:, i: j*7'),
 ('if view: return 0','if not view: return 0'),
 ('if present: return 1','if present: return 2'),
 ('if same: return 2','if same: return 0'),
 ('if light: first=0','if light: first=1'),
 ('generation: 1, op: 21','generation: 1, op: 20'),
 ('let anchor=b"c += ambient * l[4].w"','let anchor=b"c += ambient * l[5].w"'),
 ('(1.0 - metallic) * (1.0 - ed) * base','(1.0 + metallic) * (1.0 - ed) * base'),
 ('let width=gd_decimal(edit dst: digits.as_mut_slice(), n: as_u64(slot))','let width=gd_decimal(edit dst: digits.as_mut_slice(), n: as_u64(slot)+1)'),
 ('at: end, src: b"u))"','at: end, src: b"u)"'),
 ('at: pos, src: shader)','at: pos, src: shader.take(0))'),
]
mutations += [
 ('gd_fnv1a(b"CloudShadow")','gd_fnv1a(b"CloudShadows")'),
 ('scale: 0x3c03126f','scale: 0x3c03126e'),
 ('cloud_base_m: 0x42f00000','cloud_base_m: 0x42f00001'),
 ('tick_hz: 0x42700000','tick_hz: 0x42700001'),
 ('if f32_from_bits(v)<0.0: return 0','if f32_from_bits(v)<0.0: return v'),
 ('if f32_from_bits(v)>1.0: return 0x3f800000','if f32_from_bits(v)>1.0: return v'),
 ('if f32_from_bits(v)>=low: return v','if f32_from_bits(v)<=low: return v'),
 ('f32_sqrt(x*x+z*z)','f32_sqrt(x*x+x*x)'),
 ('if size>0.00001:','if size>=0.00001:'),
 ('row[2]=f32_to_bits(x/size)','row[2]=f32_to_bits(z/size)'),
 ('row[3]=f32_to_bits(z/size)','row[3]=f32_to_bits(x/size)'),
 ('g3_cloud_clamp(c.coverage)','g3_cloud_clamp(c.storm_split)'),
 ('g3_cloud_floor(v: c.scale, low: 0.00001)','g3_cloud_floor(v: c.scale, low: 0.0001)'),
 ('row[6]=c.speed','row[6]=0'),
 ('g3_cloud_clamp(c.min_transmittance)','g3_cloud_clamp(c.coverage)'),
 ('g3_cloud_floor(v: c.cloud_base_m, low: 10.0)','g3_cloud_floor(v: c.cloud_base_m, low: 1.0)'),
 ('g3_cloud_floor(v: c.tick_hz, low: 1.0)','g3_cloud_floor(v: c.tick_hz, low: 10.0)'),
 ('if held and f32_from_bits(c.speed&0x7fffffff)>0.0001','if held and f32_from_bits(c.speed&0x7fffffff)>=0.0001'),
 ('f32_from_bits(c.coverage)>0.0001 or','f32_from_bits(c.coverage)>0.0001 and'),
 ('q.op=17','q.op=18'),('q.serial=3','q.serial=1'),
 ('if baked: return 0\n\treturn gd_copy(edit dst:, at: 0, src: G3_CLOUD_SHADOW_WGSL)', 'if not baked: return 0\n\treturn gd_copy(edit dst:, at: 0, src: G3_CLOUD_SHADOW_WGSL)'),
 ('src: G3_CLOUD_HEADER)','src: G3_CLOUD_HEADER.tail(1))'),
 ('let sun = sun_in * lit_cloud_shadow','let sun = sun_in + lit_cloud_shadow'),
 ('at: pos, src: G3_CLOUD_SHADOW_WGSL)','at: pos, src: G3_CLOUD_SHADOW_WGSL.tail(1))'),
]
mutations += [
 ('if width<32 or width>16384','if width<=32 or width>16384'),
 ('if width<32 or width>16384','if width<32 or width>=16384'),
 ('width%32!=0 or height!=width/4*3','width%16!=0 or height!=width/4*3'),
 ('height!=width/4*3','height!=width/4*2'),
 ('if size!=width*height*4','if size!=width*height*3'),
 ('peak==0 or peak>=0x7f800000','peak==0 or peak>0x7f800000'),
 ('not g3_values_finite(yaw)','g3_values_finite(yaw)'),
 ('if sh.len!=27: return 5','if sh.len==27: return 5'),
 ('not g3_values_finite(sh[i])','not g3_values_finite(sh[0])'),
 ('b.len<128 or not b.eq_at(0,b"EIBL")','b.len<128 or not b.eq_at(0,b"EIBX")'),
 ('irradiance_first: 20, max_range: b.read_u32_le(12)','irradiance_first: 16, max_range: b.read_u32_le(12)'),
 ('rgba_first: 128, rgba_count: b.len-128','rgba_first: 127, rgba_count: b.len-128'),
 ('if fields.len<33: return 6','if fields.len<=33: return 6'),
 ('fields[27]=m.width','fields[27]=m.height'),
 ('fields[28]=m.height','fields[28]=m.width'),
 ('fields[29]=m.max_range','fields[29]=m.yaw'),
 ('fields[30]=m.yaw','fields[30]=0'),
 ('fields[32]=m.rgba_count','fields[32]=m.rgba_count+1'),
 ('words[27]=m.max_range','words[27]=m.yaw'),
 ('words[28]=f32_to_bits(f64_to_f32(u32_to_f64(m.width)))','words[28]=m.width'),
 ('u32_to_f64(m.width/2)','u32_to_f64(m.width/4)'),
 ('words[30]=m.yaw','words[30]=m.max_range'),
 ('q.op=13','q.op=12'),('q.serial=15','q.serial=16'),
 ('if not available: q.op=0','if available: q.op=0'),
 ('const LIT_IBL_SH: u32','const LIT_IBL_SH: i32'),
 ('to: b"let glossy = lit_ibl_glossy(r, rough);"','to: b"let glossy = lit_ibl_glossy(r, 0.0);"'),
 ('to: b"lit_ibl_irradiance(n)"','to: b"lit_ibl_irradiance(-n)"'),
 ('to: b"lit_ibl_irradiance(-n)"','to: b"lit_ibl_irradiance(n)"'),
 ('to: b"var c = lit_ibl_sky(d);"','to: b"var c = lit_ibl_sky(-d);"'),
 ('to: b"var c = lit_ibl_sky(d) +"','to: b"var c = lit_ibl_sky(d) -"'),
 ('to: b"lit_ibl_glossy(r, 0.08)"','to: b"lit_ibl_glossy(r, 0.80)"'),
]
mutations += [
 ('w[0]=f32_to_bits(-0.48)','w[0]=f32_to_bits(-0.47)'),
 ('w[6]=f32_to_bits(82000.0)','w[6]=f32_to_bits(82001.0)'),
 ('w[6]=f32_to_bits(38000.0)','w[6]=f32_to_bits(38001.0)'),
 ('w[14]=f32_to_bits(4200.0)','w[14]=f32_to_bits(4201.0)'),
 ('w[49]=f32_to_bits(-10.3)','w[49]=f32_to_bits(-10.2)'),
 ('w[25]=e.ambient','w[25]=e.sun_disc'),
 ('if index>4 or w.len<50','if index>=4 or w.len<50'),
 ('if index>4 or w.len<50','if index>4 or w.len<=50'),
 ('G3Lighting(sun: 0, fill: 8','G3Lighting(sun: 0, fill: 7'),
 ('w[40]=0x42700000','w[40]=0x42700001'),
 ('if enabled: return 1','if enabled: return 0'),
 ('if step==0: return g3_values_name(name: b"sun"','if step==0: return g3_values_name(name: b"sky"'),
 ('if step==1: return g3_values_name(name: b"fill"','if step==1: return g3_values_name(name: b"sun"'),
 ('if step==2: return g3_values_name(name: b"sky"','if step==2: return g3_values_name(name: b"sun"'),
 ('if step==3 and atmosphere','if step==3 and not atmosphere'),
]

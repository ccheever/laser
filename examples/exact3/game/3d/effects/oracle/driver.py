from pathlib import Path
import shutil

base=Path('effects/oracle').resolve()

def harvest(run,work,src,flags,update):
    glow=(src.parent/'tests/glow.rs').read_text()
    (work/'original_tests.rs').write_text(glow[glow.index('fn tracks()'):glow.index('#[test]')])
    shutil.copy(base/'glow.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'glow.rs','-o','glow')
    run('./glow')
    stock=(src/'glow.rs').read_text()
    lib=(src/'lib.rs').read_text()
    (work/'assertions.rs').write_text(lib[lib.index('macro_rules! assert_with_values'):lib.index('mod animate;')])
    body=stock[stock.index('use crate::Solid;'):stock.index("/// A solid's emission,")]+stock[stock.index("/// The payload's first slot"):]
    (work/'private.rs').write_text(body)
    change=stock.split('for (owner, glow) in changes.of::<Glow>() {',1)[1].split('\n        }\n        again')[0]
    (work/'change.rs').write_text('{'+change.replace('self.', 'g.')+'}')
    convert=(base/'glow.rs').read_text().split('type T =',1)[1].split('fn reading(')[0]
    header=(work/'original_tests.rs').read_text().split('/// The first displayed')[0]
    (work/'original_tests.rs').write_text(header+'type T ='+convert+(base/'adapter/key.rs').read_text())
    shutil.copy(base/'owners.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'owners.rs','-o','owners')
    run('./owners')
    surface(run,work,src,flags)
    particle(run,work,src,flags)
    for name in ('tracks','clocks','drawn','owners','deadlines','text','air','dead','splices','builders','emitters','placement','particle_rows'):
        data=(work/(name+'.bin')).read_bytes()
        path=base/(name+'.hex')
        if update: path.write_text(''.join(data[i:i+80].hex()+'\n' for i in range(0,len(data),80)))
        assert data==bytes.fromhex(path.read_text()), 'stock effect drift: '+name

def cases(info,literal):
    code=''
    info['vectors']={}
    for name,size in [('tracks',96),('clocks',40),('drawn',72)]:
        data=bytes.fromhex((base/(name+'.hex')).read_text())
        assert len(data)%size==0
        info['vectors'][name]=len(data)//size
        code+=literal('G3_GLOW_'+name.upper(),data)
    info['vectors']['displayed_phases']=info['vectors']['clocks']*256
    for name in ('owners','deadlines','text'):
        data=bytes.fromhex((base/(name+'.hex')).read_text())
        code+=literal('G3_GLOW_'+name.upper(),data)
    info['vectors'].update(owner_edits=200,deadlines=36,glow_shader_bytes=len(data))
    for name in ('air','dead','splices'):
        code+=literal('G3_'+name.upper(),bytes.fromhex((base/(name+'.hex')).read_text()))
    code+=literal('G3_ANCHORS',(base/'anchors.txt').read_bytes())
    info['vectors'].update(atmospheres=16,growth=20,deadline_edits=192,shader_combinations=16)
    for name,count,stride in [('builders',64,328),('emitters',96,332),('placement',64,108),('particle_rows',240,112)]:
        data=bytes.fromhex((base/(name+'.hex')).read_text())
        assert len(data)==count*stride+(16 if name=='builders' else 0)
        code+=literal('G3_'+name.upper(),data)
        info['vectors'][name]=count
    code+=(base/'particle.lsrk').read_text()+'\n'
    code+=(base/'surface.lsrk').read_text()+'\n'
    return code+(base/'glow.lsrk').read_text()+'\n'+(base/'owners.lsrk').read_text()

mutations=[
    ('return G3Glow(track:)','return G3Glow(track: 0)'),
    ('not g3_values_nonnegative(tracks[at+i])','not g3_values_finite(tracks[at+i])'),
    ('dst[3]=0x3f800000\n\tdst[7]=','dst[3]=0\n\tdst[7]='),
    ('dst[c+4]=tracks[at+3+c]','dst[c+4]=tracks[at+c]'),
    ('gc_sampling_f32(tracks[at+10])','gc_sampling_f32(0)'),
    ('dst[8+i]=tracks[at+6+i]','dst[8+i]=tracks[at+5+i]'),
    ('tick_hi: as_u32(tick>>32), phase: f32_from_bits(phase)','tick_hi: 0, phase: f32_from_bits(phase)'),
    ('phase: f32_from_bits(phase), start_lo: words[8]','phase: f32_from_bits(0), start_lo: words[8]'),
    ('start_hi: words[9]','start_hi: 0'),
    ('start_phase: words[10]','start_phase: 0'),
    ('ticks: words[11]','ticks: 0'),
    ('let goal=f32_from_bits(words[c+4])','let goal=f32_from_bits(words[c])'),
]

mutations += [
    ('if cmp<0: lo=mid+1','if cmp<0: hi=mid'),
    ('return mid|G3_GLOW_FOUND','return mid'),
    ('if bank.len-end<15','if bank.len-end<=15'),
    ('if field==1 and (flags&2)!=0','if field==1 and (flags&1)!=0'),
    ('bank[next]=bank[next]+key.len','bank[next]=bank[next]'),
    ('bank[1]=used-n\n\t\top=3','bank[1]=used\n\t\top=3'),
    ('bank[4+slot*15]&1','bank[4+slot*15]&2'),
    ('dst[48+i*4+j]','dst[47+i*4+j]'),
    ('if dst.len<96: return false\n\tlet at=5+','if dst.len<=96: return false\n\tlet at=5+'),
    ('2+(count+1)*15','2+(count+1)*14'),
    ('return gd_fnv1a(b"Glow")','return gd_fnv1a(b"Glows")'),
    ('return g3_values_name(name: b"Glow",','return g3_values_name(name: b"glow",'),
    ('let end=gc_looks_deadline(start:, ticks:, bits:)','let end=gc_looks_deadline(start:, ticks:, bits: 0)'),
    ('if i==2: return 11','if i==2: return 10'),
    ('as_u64(n)+3+mix.size','as_u64(n)+2+mix.size'),
    ('to: b"var c = lit_glow(m)"','to: b"var c = lit_glow(n)"'),
    ('if gd_find(src: src.tail(first+pat.len), pat:)!=GD_NONE','if gd_find(src: src.tail(first+pat.len), pat:)==GD_NONE'),
    ('part: G3_GLOW_SUFFIX','part: G3_GLOW_CHANNEL'),
]

def surface(run,work,src,flags):
    # Keep private logic verbatim, feeding one owner at a time. Typed
    # handles and kept shader snippets are inputs to the splice.
    t=(src/'effects.rs').read_text()
    copy=lambda a,b:t[t.index(a):t.index(b,t.index(a))]
    out='''const WGSL:&str="var s: FxSurface;\nif (pat == 8u) {\nrim: f32,\n}\ns.rim = m[7].w;\nif ((flags & 512u) != 0u) {\ns.rim = o[3].z;\n}";
'''
    out+=copy('#[derive(Default)]','pub(crate) struct Hooks').replace('atmo: Option<PayloadId>', 'index: u32')
    out+=copy('fn apply_translucency','impl Effects {')+'impl Effects {\n'
    out+=copy('    pub(crate) fn text(', '    pub(crate) fn sync(').replace('self.atmo.expect("effects registered").index()','self.index').replace('crate::text::shader!("timber.wgsl")','"timber\\n"')
    out+='fn atmosphere(&mut self,owner:&Owner,value:Option<&Atmosphere>)->bool{let mut changed=false;\n'
    out+=copy('                match value {','\n            }\n            if changed')+'\nchanged }\n'
    out+='fn model(&mut self,view:Option<ViewId>,owner:&Owner,look:Option<&Probe>){\n'
    out+=copy('            self.deadlines\n                .retain','\n        }\n    }\n\n    pub(crate) fn note_record')+'\n}\n'
    out+=copy('    pub(crate) fn note_record','#[cfg(test)]')
    (work/'surface_reference.rs').write_text(out)
    for name in ['anchors.txt','surface.rs']: shutil.copy(base/name,work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'surface.rs','-o','surface')
    run('./surface')

mutations += [
    ('G3GrowTrack(start_tick:, duration_ticks:, from_scale:, to_scale:)','G3GrowTrack(start_tick:, duration_ticks:, from_scale: to_scale, to_scale:)'),
    ('ticks: track.duration_ticks, bits: 0','ticks: 0, bits: 0'),
    ('if tag>11: return G3SurfacePattern','if tag>=11: return G3SurfacePattern'),
    ('if tag>3: return G3SurfaceEffect','if tag>=3: return G3SurfaceEffect'),
    ('return gd_fnv1a(b"Atmosphere")','return gd_fnv1a(b"atmosphere")'),
    ('return g3_values_name(name: b"Atmosphere"','return g3_values_name(name: b"atmosphere"'),
    ('wind_x: f32_to_bits(0.85)','wind_x: f32_to_bits(0.8)'),
    ('dst[12]=a.rim_r','dst[12]=a.rim_b'),
    ('if f32_from_bits(a.tick_hz)>1.0','if f32_from_bits(a.tick_hz)>0.0'),
    ('if enabled: return flags|option','if enabled: return flags&option'),
    ('if step==3 and not have_light','if step==3 and have_light'),
    ('if overlay: return 1','if not overlay: return 1'),
    ('if owner[i]!=key[i]: return 1','if owner[i]==key[i]: return 1'),
    ('if changed==0 or op==3','if changed!=0 or op==3'),
    ('if model: n=2','if model: n=1'),
    ('bank[1]=end-n','bank[1]=end'),
    ('if bank[at+2]==1 and bank[at+3]==view','if bank[at+2]==1 and bank[at+3]!=view'),
    ('active: animated, end: 0xffffffffffffffff','active: animated, end: 0'),
    ('if end>maximum: maximum=end\n\t\t\tstatus=1','if end<maximum: maximum=end\n\t\t\tstatus=1'),
    ('held[16])>0.0 and f32_from_bits(held[18])','held[16])>0.0 or f32_from_bits(held[18])'),
    ('if previous!=0: n=as_u64(previous)*2','if previous!=0: n=as_u64(previous)*3'),
    ('n: as_u64(index))','n: as_u64(index)+1)'),
    ('(stage==4 and not models)','(stage==4 and models)'),
    ('stage==9 and models and (flags&4)!=0','stage==9 and models and (flags&4)==0'),
    ('part: G3_FX_TRANSLUCENCY','part: timber'),
    ('if (flags&1)!=0: at=gd_text','if (flags&1)==0: at=gd_text'),
]

def particle(run,work,src,flags):
    t=(src/'particles.rs').read_text()
    copy=lambda a,b:t[t.index(a):t.index(b,t.index(a))]
    body=copy('struct LiveEmitter','impl Particles3D {')
    body+='impl Particles3D {\n'+copy('    fn until(', '    fn draw(')+'}\n'
    body+='fn place(posed: Posed,view:&ViewMath)->Option<Placed>{\n'
    body+=copy('            let p = posed.payload;', '\n        });')+'\n}\n'
    body+=t[t.index('fn encode(e:'):]
    (work/'particle_source.rs').write_text('const PAYLOAD:usize=160;\n'+body)
    shutil.copy(base/'particle.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'particle.rs','-o','particle')
    run('./particle')

mutations += [
    ('return gd_fnv1a(b"Emitter3D")','return gd_fnv1a(b"Emitter3d")'),
    ('name: b"Emitter3D", edit dst:', 'name: b"emitter3D", edit dst:'),
    ('if count>4096: return 4096','if count>4096: return 4095'),
    ('f32_to_bits(4000.0)','f32_to_bits(4001.0)'),
    ('e.fade_in=1','e.fade_in=0'),
    ('if hi<lo or hi!=hi','if hi<lo and hi!=hi'),
    ('e.end_b=args[6]','e.end_b=args[5]'),
    ('if f32_from_bits(args[0])>1.0: e.tick_hz','if f32_from_bits(args[0])<1.0: e.tick_hz'),
    ('gm_ceil(seconds)','gm_floor(seconds)'),
    ('if exponent<150: return mantissa>>(150-exponent)','if exponent<150: return mantissa>>(151-exponent)'),
    ('e.start_tick+n+2','e.start_tick+n+1'),
    ('if life<0.05: life=0.05','if life<0.05: life=0.04'),
    ('if not g3_emitter_vec(x:, y:, z:)','if not g3_emitter_vec(x:, y:, z: y)'),
    ('g3_values_nonnegative(spawn.z)','g3_values_finite(spawn.z)'),
    ('spawn.tag>=2 and not','spawn.tag>2 and not'),
    ('not g3_values_nonnegative(e.velocity_spread)','not g3_values_finite(e.velocity_spread)'),
    ('not g3_values_finite(e.end_a)','not g3_values_finite(e.start_a)'),
    ('not g3_values_nonnegative(e.stretch)','not g3_values_finite(e.stretch)'),
    ('if dst.len<40 or spawn.tag>3','if dst.len<=40 or spawn.tag>3'),
    ('dst[31]=e.seed','dst[31]=e.count'),
    ('dst[3]=0x40000000','dst[3]=0x3f800000'),
    ('dst[33]=x','dst[33]=y'),
    ('4+8*(rows+1)','4+8*(rows+2)'),
    ('pool[first+i]=pool[first+n+i]\n\tfor i in 0..<rows:','pool[first+i]=pool[first+i]\n\tfor i in 0..<rows:'),
    ('if bank[p+2]!=scope or bank[p+3]!=view','if bank[p+2]!=scope and bank[p+3]!=view'),
    ('if pool[first+j]!=key[j]: same=false\n\t\tif same:','if pool[first+j]==key[j]: same=false\n\t\tif same:'),
    ('bank[next]=bank[next]+1','bank[next]=bank[next]+2'),
    ('bank[at+5]=as_u32(e.looping)','bank[at+5]=as_u32(e.fade_in) + 1'),
    ('generation: 1-e.blend','generation: e.blend'),
    ('bank[p+2]==1 and bank[p+3]==view: return g3_particles_drop','bank[p+2]==1 and bank[p+3]!=view: return g3_particles_drop'),
    ('if bank[p+5]!=0: return G3Progress','if bank[p+5]==0: return G3Progress'),
    ('if not ready or not colour or not linear','if not ready or not colour or linear'),
    ('offset: start+0x1000000000000000','offset: start+0x1000000000000001'),
    ('if step==4: count=160','if step==4: count=156'),
    ('if step==10: target=27','if step==10: target=26'),
    ('name: b"p3d_fragment"','name: b"p3d_fragmenT"'),
    ('p.read_u32_le(48+i*4)','p.read_u32_le(52+i*4)'),
    ('if payload.len<160: return 1','if payload.len<=160: return 1'),
    ('g3_particles_abs(p: payload, at: 80)','g3_particles_abs(p: payload, at: 88)'),
    ('if ((corner>>i)&1)==0: return -half','if ((corner>>i)&1)==0: return half'),
    ('dst[5]=g3_particles_tint(payload)','dst[5]=0'),
]

mutations += [
    ('curve:, full: false)', 'curve:, full: true)'),
    ('if tag==1: return G3ParticleBlend','if tag==0: return G3ParticleBlend'),
    ('if tag>3: return G3ParticleShape','if tag>=3: return G3ParticleShape'),
    ('if tag==2 or tag==3: return G3SpawnShape','if tag==2 and tag==3: return G3SpawnShape'),
]

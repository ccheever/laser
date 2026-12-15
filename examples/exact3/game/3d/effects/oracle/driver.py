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
    for name in ('tracks','clocks','drawn','owners','deadlines','text','air','dead','splices'):
        data=(work/(name+'.bin')).read_bytes()
        path=base/(name+'.hex')
        if update: path.write_text(''.join(data[i:i+80].hex()+'\n' for i in range(0,len(data),80)))
        assert data==bytes.fromhex(path.read_text()), 'stock glow drift: '+name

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
    code+=(base/'surface.lsrk').read_text()+'\n'
    return code+(base/'glow.lsrk').read_text()+'\n'+(base/'owners.lsrk').read_text()

mutations=[
    ('return G3Glow(track:)','return G3Glow(track: 0)'),
    ('not g3_values_nonnegative(tracks[at+i])','not g3_values_finite(tracks[at+i])'),
    ('dst[3]=0x3f800000','dst[3]=0'),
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
    ('bank[1]=used-n','bank[1]=used'),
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
    ('if end>maximum: maximum=end','if end<maximum: maximum=end'),
    ('held[16])>0.0 and f32_from_bits(held[18])','held[16])>0.0 or f32_from_bits(held[18])'),
    ('if previous!=0: n=as_u64(previous)*2','if previous!=0: n=as_u64(previous)*3'),
    ('n: as_u64(index))','n: as_u64(index)+1)'),
    ('(stage==4 and not models)','(stage==4 and models)'),
    ('stage==9 and models and (flags&4)!=0','stage==9 and models and (flags&4)==0'),
    ('part: G3_FX_TRANSLUCENCY','part: timber'),
    ('if (flags&1)!=0: at=gd_text','if (flags&1)==0: at=gd_text'),
]

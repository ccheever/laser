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
    for name in ('tracks','clocks','drawn','owners','deadlines','text'):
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

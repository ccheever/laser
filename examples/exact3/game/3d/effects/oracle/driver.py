from pathlib import Path
import shutil

base=Path('effects/oracle').resolve()

def harvest(run,work,src,flags,update):
    glow=(src.parent/'tests/glow.rs').read_text()
    (work/'original_tests.rs').write_text(glow[glow.index('fn tracks()'):glow.index('#[test]')])
    shutil.copy(base/'glow.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'glow.rs','-o','glow')
    run('./glow')
    for name in ('tracks','clocks','drawn'):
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
    return code+(base/'glow.lsrk').read_text()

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

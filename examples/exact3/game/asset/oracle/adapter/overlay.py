"""Copy only declarations, API documentation, const facade and original tests."""
from pathlib import Path
import os, re
here=Path(__file__).parent
src=Path(os.environ['R'])/'src'
dst=Path(os.environ['S'])/'overlay/game/asset/src'
def lines(mod,*ranges):
    text=(src/(mod+'.rs')).read_text().splitlines(True)
    return ''.join(''.join(text[start-1:end]) for start,end in ranges)
def emit(mod,header='',tail=''):
    bridge=here/(mod+'.rs')
    body=bridge.read_text() if bridge.exists() else ''
    if mod in ('record','model_picture'):
        body=const_methods((src/(mod+'.rs')).read_text(),body)
    (dst/(mod+'.rs')).write_text(header+'\n'+body+'\n'+tail)
lib=(src/'lib.rs').read_text().replace('[3, self.0]', '{let v=k::ga_words(self.0).unwrap(); [v.kind,v.value]}')
def plain(a):
    return re.sub(r'(?m)^ *#\[data.*\]\n','',a.replace(', Data)]',')]')).replace('Data, Registration','Registration')
from const import dispatch, const_methods
emit('lib',plain(dispatch(lib))+'\nmod data;')
emit('data')
emit('record',lines('record',(1,96),(139,164),(192,247)),lines('record',(564,581))+"pub fn sound(b:&[u8])->Result<SoundRecord<'_>,Refused>{open_sound(b,0)}")
emit('catalogue',lines('catalogue',(1,31),(33,101)).replace('Seeded, ','').replace(', RECT',''))
emit('model_picture',lines('model_picture',(1,23),(75,78),(114,121)))
emit('model',lines('model',(1,21),(23,72)))
emit('animation',lines('animation',(1,26),(29,29),(32,86),(107,115),(135,140)).replace('sections:','pub(crate) sections:'))
emit('animation_write',lines('animation_write',(1,18)))
emit('animation_owner',lines('animation_owner',(1,14)).replace('bytes: Vec<u8>,','bytes: Vec<u8>, state: [u32;2],'),lines('animation_owner',(59,None)))
emit('skeleton')
emit('bundle',lines('bundle',(1,9),(13,13),(16,46)).replace(", Capability",""))
emit('arrival',lines('arrival',(1,18),(20,31),(40,71),(202,214)).replace(', Hasher',''))
emit('animated_arrival')
emit('facts',plain(lines('facts',(1,38))).replace('    rows:','    pub(crate) rows:'))

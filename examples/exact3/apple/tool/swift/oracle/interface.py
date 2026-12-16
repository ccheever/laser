"""Map each input field once, in the lead's stable record order."""
from pathlib import Path
import re

def fields(name):
    source=Path('../types.lsrk').read_text()
    return re.findall(r'(\w+): (u\d+)',source.split('pub record '+name+':')[1].split('\n\n')[0])

def shared(root, capture):
    path=root/'images.rs'
    path.write_text(path.read_text()+'''
impl ImageEvents {
    pub(super) fn swift_bits(&self) -> [u8; 2] { [self.load as u8, self.error as u8] }
}
''')
    words=[]
    seed=[]
    for i,(field,kind) in enumerate(fields('AtSwiftHooks')):
        if kind=='u8':
            words.append('self.'+field+' as u8')
            seed.append(f'h.{field} = bits[{i}] != 0;')
        elif field=='delivery':
            words.append('self.delivery as u8')
        elif field in ('auth','world_surface'):
            words.append('self.'+field+'.is_some() as u8')
        else:
            words.append('0')
    words.extend('self.owner.'+k+' as u8' for k,t in fields('AtOwnerPolicy'))
    words.extend('self.image_events.swift_bits()['+str(i)+']' for i in (0,1))
    assert len(words)==121
    common=Path('oracle/input.rs').read_text().replace('/* fields */',',\n'.join(words))
    if capture:
        common+='\n'+Path('oracle/capture.rs').read_text().replace('/* seed */','\n'.join(seed))
    return common

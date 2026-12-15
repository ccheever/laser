from pathlib import Path
folder=Path('controls/oracle')
def read(n):return (folder/(n+'.rs')).read_text()
def bridge():
    return read('adapter')+read('pack')+Path('styles/oracle/pack.rs').read_text()
def expose(s):
    return s.replace('fn cases() -> Vec<Control>', 'pub(super) fn cases() -> Vec<Control>').replace('fn controls() -> Vec<Control>', 'pub(super) fn controls() -> Vec<Control>').replace('fn positioned_min_content() -> Control','pub(super) fn positioned_min_content() -> Control')
def runner(s):
    return s.replace('fn axis_extent(', 'pub(super) fn axis_extent(').replace('fn union(', 'pub(super) fn union(')
def files(native=False):
    top='pub fn lc_cases()->Vec<Control>{let mut v=all();v.extend(effect_controls::controls());v.extend(flex_keywords::cases());v.push(flex_keywords::positioned_min_content());v}'
    body=bridge() if native else 'use crate::{document,property};'+read('pack')+Path('styles/oracle/pack.rs').read_text()
    top+='\npub mod lc_controls {'+body+'\n'+read('grammar' if native else 'record')+'}\n'
    return {'controls/mod.rs':top,'controls/flex_keywords.rs':expose,'controls/effect_controls.rs':expose,'controls/read.rs':runner,
            'controls/families.rs':lambda s:s.replace('fn size(units:','pub(super) fn size(units:'),
            'controls/tests.rs':lambda s:s.replace('fn write_frames(', 'pub(super) fn write_frames(')}
modules=files()
support=''

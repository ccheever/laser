"""Bring the original private trial fixtures into a scratch-only test module."""
import os
from pathlib import Path
s=Path(os.environ['S'])
r=Path(os.environ['RUST_TREE'])/'location'
src=r/'src'
# Preserve the private paths used by the test-only alternative spellings.
for name in ['codec','model','declared','entity','url','restore','redirect','projection']:
    f=s/(name+'.rs')
    f.unlink(missing_ok=True)
    f.symlink_to(src/f.name)
for name in ['cases','grouped','nested','prefix','owners']:
    (s/(name+'.rs')).write_text((src/'trial'/(name+'.rs')).read_text())
p=(src/'trial/properties.rs').read_text()
(s/'generator.rs').write_text(p[p.index('struct Generator'):p.index('#[test]')])
p=(r/'tests/declared.rs').read_text()
(s/'draw.rs').write_text(p[p.index('struct Draw'):p.index('#[test]')])
p=(src/'s1_tests.rs').read_text()
(s/'notes.rs').write_text(p[p.index('fn notes_routes'):p.index('#[test]')])
p=(src/'lib.rs').read_text().split('#[cfg(test)]')[0]
# The added module only accesses the private fixture codecs and generators.
(s/'harvest.rs').write_text(p+'\nmod cases; mod owners; mod grouped; mod nested; mod prefix;\n'+
    'include!(concat!(env!("LOC_ORACLE"),"/harvest.rs"));\n')
# Test-only generators stay at the pin, including the assertions in scaled.
p=(src/'trial/tie.rs').read_text()
(s/'tie_inputs.rs').write_text(p[p.index('fn shared_key'):p.index('pub fn measurements')]+p[p.index('fn scaled'):p.index('#[test]')])

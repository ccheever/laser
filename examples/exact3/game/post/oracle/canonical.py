# Retain the reference's operation order, substituting only its platform math.
import os,pathlib
src=(pathlib.Path(os.environ['RUST_TREE'])/'game/post/src/agx.rs').read_text()
body=src.split('pub fn map_rgb(self, rgb: [f32; 3]) -> [f32; 3] {')[1].split('\n    }')[0]
for old,new in [('self.exposure.exp2()','libm::exp2f(self.exposure)'),('c.max(1e-10).log2()','libm::log2f(c.max(1e-10))'),('c.powf(power)','libm::powf(c,power)'),('c.powf(2.2)','libm::powf(c,2.2)')]:
    assert body.count(old)==1
    body=body.replace(old,new)
print('fn canonical(v:AgX,rgb:[f32;3])->[f32;3]{',body.replace('self.','v.'),'}')

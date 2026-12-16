from pathlib import Path
import re, shutil
from check import work

def extract(tests,examples):
    style=(tests/'text_styles.rs').read_text()
    box=(tests/'box_shadow.rs').read_text()
    paint=(tests/'appearance/paint.rs').read_text()
    pixels=(tests/'appearance/paint_pixels.rs').read_text()
    def between(text,a,b):
        return text[text.index(a):text.index(b,text.index(a))]
    blank=between(pixels,'fn a_blank_capture','fn on_corner_aa')
    for marker in ['    assert!(\n        !plain','    assert!(plain.']:
        assert blank.count(marker)==1
        blank=blank.replace(marker,'''    println!("{}",json!(["plain",pixels.bytes,pixels.width,pixels.height,pixels.channels,
        plain.x,plain.y,plain.w,plain.h,plain.is_presented(&pixels)]));
'''+marker)
    (examples/'pixels.in').write_text((work/'pixels.in').read_text()+blank)
    (examples/'paint.in').write_text(between(paint,'const KINDS','fn source')+between(paint,'fn violations','#[test]'))
    shadow=re.findall(r'compile_contract\(\s*("[^"]+"),\s*(r#+".*?"#+),\s*\)',box,re.S)
    assert len(shadow)==box.count('#[test]')
    select=between(style,'for (content, accepted) in [','] {').split(' in [')[1]
    (examples/'fixtures.in').write_text(between(style,'fn fixture(', '#[test]')+
        'const SHADOW:&[(&str,&str)]=&['+','.join(f'({k},{v})' for k,v in shadow)+'];\n'+
        'const SELECTABLE:&[(&str,bool)]=&['+select+'];\n')
    shutil.copyfile('oracle/fixtures.rs',examples/'fixtures.rs')

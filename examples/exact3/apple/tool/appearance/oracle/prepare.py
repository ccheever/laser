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
    cases=between(style,'let mut cases = vec![','for (id, weight, alignment) in cases')
    colour=between(paint,'let light = serde_json','assert_eq!(&fills["first"]')
    colour=colour.replace('let fills = &row["fills"][stage];','')
    (examples/'observations.in').write_text('''
fn observations() {
    for state in 0..3 {
        '''+cases+'''
        for (slot,(id,weight,alignment)) in cases.iter().enumerate() {
            println!("{}",json!(["reference",state,slot,id,weight,alignment]));
        }
    }
    for system in [false,true] {
        let row=json!({"systemDark":system});
        let mut index=0;
        '''+colour+'''
            for (field,rgba) in [fill,edge,edge,&light].into_iter().enumerate() {
                let value=rgba.as_array().unwrap().iter().fold(0u32,|acc,v|(acc<<8)|u32::from(u8::try_from(v.as_u64().unwrap()).unwrap()));
                println!("{}",json!(["colour",index,system,field,value,stage]));
            }
            index+=1;
        }
    }
}
''')
    appearance=(tests/'appearance.rs').read_text()
    native=between(appearance,'let cases = [', 'let mut device = Simulator::named')
    (examples/'controls.in').write_text('fn controls(){'+native+'''
    for (i,(seed,prefix)) in cases.iter().enumerate() {
        for suffix in [""," diagnostic"] {
            let message=format!("{prefix}{suffix}");
            let count=usize::from(!message.is_empty());
            let expected=if prefix.is_empty(){count==0}else{message.starts_with(prefix)};
            println!("{}",json!(["observe",0,i,114,count,message,expected,seed]));
        }
        if i>0 {
            let short=&prefix[..prefix.len()-1];
            println!("{}",json!(["observe",0,i,114,1,short,short.starts_with(prefix),seed]));
        }
    }
}
''')
    needles=re.findall(r'serde_json::json!\(\["(stage 0 Enabled hover|stage 0 button hit|front scroller hides overflowing control behind it)"\]\)',appearance)
    assert len(needles)==3
    counts=re.findall(r'assert_eq!\(row\["comparisons"\], (\d+),',appearance)
    assert len(counts)==3
    inline=re.search(r'assert_eq!\(row\["comparisons"\], (\d+),',paint)[1]
    with (examples/'controls.in').open('a') as f:
        f.write('fn reports(){\n')
        for mode,(expected,limit) in enumerate(zip(needles+[''],counts[1:]+['0',inline]),1):
            f.write('let expected="'+expected+'";\n')
            f.write(f'let mode={mode};let limit={limit};\n')
            f.write('''
                for seed in 0..=usize::from(mode!=4) {
                    for n in [limit,limit+1] {
                        for message in ["",expected,"bad"] {
                            let len=usize::from(!message.is_empty());
                            let pass=(mode==3 || limit==n) && message==if seed==0 {""} else {expected};
                            println!("{}",json!(["observe",mode,seed,n,len,message,pass,"probe"]));
                        }
                    }
                }
''')
        f.write('}\n')

"""Use the same private reference bodies as the established vector probes."""
def append(oracle,work,hud):
    with (work/'src/hud.rs').open('a') as f:
        f.write('''
pub(super) fn generated_layout(text:&str,alignment:Alignment)->Vec<u8>{
    let position=Vec2::new(3.5,11.);
    let size=14.;
    let mut all=Vec::<u8>::new();
'''+hud[hud.index('let unit = size'):hud.index('let hash=all')]+'''
    all
}
''')
    body=(oracle/'report.rs').read_text().split('for i in 0..96u32 {')[1].split('crate::row("report", &w);')[0]
    body=body.replace('let mode = i / 16;', 'let mode = (i / 16) % 6;')
    body=body.replace('let key = sort::pack(','''meta=(crate::random(&mut seed)&0xffff0000)|((i>>8)&255)<<8|(i&255);
        let key = sort::pack(''')
    with (work/'src/report.rs').open('a') as f:
        f.write('''
pub(super) fn generated_reports()->u32{
    let mut seed=0xf026ed2;
    let mut total=0;
    for i in 0..1_048_576u32 {
'''+body+'''
        let mut dst=[0;7];
        let tag=producer.as_bytes();
        let ok=k::g2_describe(tag,false,key,meta,&mut dst).unwrap();
        assert_eq!(ok,w[5]!=0,"desc {i} {w:?}");
        if ok {assert_eq!(dst[..6],w[6..12],"desc {i} {w:?}");}
        let ok=k::g2_describe_text(tag,tint,meta,&mut dst).unwrap();
        assert_eq!(ok,w[12]!=0,"text {i} {w:?}");
        if ok {assert_eq!(dst[..3],w[13..16],"text {i} {w:?}");}
        let ok=k::g2_bounds(meta,tint,w[26],false,&p,&mut dst).unwrap();
        assert_eq!(ok,w[28]!=0,"bounds {i} {w:?}");
        if ok {assert_eq!(dst[..],w[29..36],"bounds {i} {w:?}");}
        total+=1;
    }
    total
}
''')
    with (work/'src/lib.rs').open('a') as f:
        f.write('\nextern crate k;\n'+(oracle/'generated.rs').read_text())

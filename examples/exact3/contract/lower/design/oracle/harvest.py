from stage import lower, overlay, oracle

def attach(adapted):
    import shutil
    packet=lower/'src/theme/design_packet.rs'
    if not adapted:
        with (lower/'src/theme/rows.rs').open('a') as f: f.write((oracle/'adapter/declared.inc').read_text())
    if not packet.exists():
        shutil.copyfile(oracle/'reference.rs',packet)
        shutil.copyfile(oracle/'document.rs',lower/'src/theme/design_doc.rs')
        with (lower/'src/theme.rs').open('a') as f: f.write('\nmod design_doc;\n')
        with (lower/'src/theme/scan.rs').open('a') as f: f.write('\n'+(oracle/'forest.rs').read_text())
        with (lower/'src/theme.rs').open('a') as f: f.write('\nmod design_packet;\n')
    for source,extra in [('theme.rs','scale_cases.rs'),('theme.rs','color_cases.rs'),('theme/rows.rs','scope_cases.rs'),('theme/rows.rs','font_cases.rs'),('theme.rs','lint.rs'),('theme.rs','conditions.rs'),('theme.rs','mentions.rs'),('theme.rs','span_cases.rs'),('theme/scan.rs','read_cases.rs'),('theme.rs','key_cases.rs'),('theme/bind.rs','admit_cases.rs'),('theme.rs','binder_cases.rs'),('theme.rs','package_cases.rs'),('theme/scan.rs','scan_cases.rs'),('theme.rs','fold_cases.rs'),('theme.rs','design_cases.rs'),('theme/retained.rs','retention.rs'),('theme/scan.rs','forest_cases.rs'),('theme.rs','document_cases.rs')]:
        with (lower/'src'/source).open('a') as f:
            text=(oracle/extra).read_text()
            if extra=='scale_cases.rs' and adapted:
                text=text.replace('use crate::scale;', 'use crate::theme::design_scale as scale;').replace(
                    'values.iter().find_map(|v|scale::refusal(kind,"gap",v))','scale::refusal(kind,"gap",&values)')
            if extra=='scope_cases.rs' and adapted:
                text=text.replace('let got=typed(', 'let got=design_typed(')
            if extra=='font_cases.rs' and adapted:
                a=text.index('            let snapshot=Fonts::of')
                b=text.index('            let positions:',a)
                text=text[:a]+'''            let (snapshot,within)=super::scan::design_fonts(&file,&attrs,children,&declared);
            let actions:Vec<u32>=names.iter().map(|n|
                match super::scan::design_row_font(n,&snapshot) {
                    Some(None)=>0,Some(Some(f))=>{assert_eq!(Some(&f),snapshot.as_ref());1},None=>2
                }).collect();
'''+text[b:]
            if extra=='span_cases.rs' and adapted:
                # The lead imports the raw helpers from K. Exercise their
                # standalone ABI on the very same inputs as the mapped API.
                marker='            let v = token_span_in(&sources, &params, &origin, line, 21);'
                assert text.count(marker)==1
                text=text.replace(marker,marker+'''
            let mut raw=[0u32;5];
            let kind=crate::ffi::cl_theme_token_span(&sources,1,tag,payload,line,21,&mut raw).unwrap();
            let original=match kind {
                0=>Span::default(),
                1=>Span::at(raw[1],raw[2],raw[3],raw[0]),
                2=>params[raw[0] as usize].param.default_span,
                3=>match &origin { Origin::Inline(list)=>list[raw[0] as usize], _=>unreachable!() },
                _=>unreachable!()
            };
            assert_eq!(original,v);
''')
                text+='''
#[test]
fn design_map_bands() {
    for band in [0,1,127,255,256] {
        for line in [0,1,9,10,1048575,1048576] {
            assert_eq!(crate::ffi::cl_package_band_line(band,line).unwrap(),
                       packages::banded(band as usize,line));
        }
    }
}
'''
            if extra=='forest_cases.rs' and adapted:
                assert text.count('crate::class::rows(')==1
                text=text.replace('crate::class::rows(', 'design_class(')
            f.write('\n'+text)

def harvest(run,label):
    public=run(label+'_public',['cargo','run','--offline','--locked','-p','contract-lower','--example','design_harvest'],overlay)
    actual=''.join(s+'\n' for s in public.splitlines() if s[:2] in ('B ','L ','U '))
    assert actual and actual==(oracle/'vectors.tsv').read_text(),label+' public answers drifted'
    attach(label=="adapter")
    private=run(label+'_private',['cargo','test','--offline','--locked','-p','contract-lower','--lib','design_','--','--nocapture','--test-threads=1'],overlay)
    cases=''.join(s.split('DESIGN ',1)[1]+'\n' for s in private.splitlines() if 'DESIGN [' in s)
    assert cases and cases==(oracle/'private.jsonl').read_text(),label+' private answers drifted'

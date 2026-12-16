"""Lift just the fixture constructors, stopping before device or filesystem effects."""
def controls(tree):
    tests=tree/'apple/tool/tests'
    vectors=(tests/'vectors.rs').read_text()
    images=(tests/'images/bytes.rs').read_text()

    def section(text,start,end):
        pos=text.index(start)
        return text[pos:text.index(end,pos)]

    def project(label,body,value):
        return '{\n'+body+'\nmatch contract::compile(&('+value+')) { Ok(plan) => inspect(&plan), Err(error) => refused.push(format!("'+label+' {error:?}")) }\n}\n'

    control=section(images,'let authored =','fs::write(source.join("app.contract"), control)')
    vec=section(vectors[vectors.index('fn vector_feature_bytes_are_attributed'):],
                'let text =','fs::write(source.join("app.contract"), lines.join')
    both=section(vectors[vectors.index('fn vector_and_image_catalogue_keeps_image_symbols'):],
                 'let mut text =','fs::write(source.join("app.contract"), text)')
    rows=section(vectors[vectors.index('fn vectors_match_native_views_and_refuse_mutations'):],
                 'let text =','fs::write(')
    return ('fn controls() { let mut refused = Vec::new();\n'+project('image_control',control,'control')+project('vector_control',vec,'lines.join("\\n") + "\\n"')+
            project('mixed',both,'text')+'for count in [8,64] {'+
            project('rows_{count}',rows,'text.replace("range(8)", &format!("range({count})"))')+'} fs::write("refusals.txt", refused.join("\\n")).unwrap(); }\n' )

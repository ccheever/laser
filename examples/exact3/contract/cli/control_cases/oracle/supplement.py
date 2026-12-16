"""Issue remaining CLI inputs independently of stock runtime assertions."""
import re

def probes(src,group):
    tests=[]
    def extract(prefix):
        return src.split('fn '+prefix,1)[1].split('\n}',1)[0].split('{',1)[1]
    def push(key,body):
        tests.append(('probe_'+key,body))
    if group=='it/alert_parts':
        case=extract('a_shape_the_source_does_not')
        names='\n'.join(re.findall(r'(?ms)^    let .*?;',case))
        calls=re.findall(r'parts\(&(dialog\(.*?\]\))\)',case)
        assert len(calls)==11
        push('dialogs',names+'\n'+'\n'.join('let _=crate::entry::compile(&app(&'+c+'));' for c in calls))
    if group in ('it/headings','it/document'):
        cases=['font_inherit_clears'] if group=='it/headings' else [
            'the_innermost_active','scroll_document_marks','routes_declare_their']
        for prefix in cases:
            case=extract(prefix)
            inputs=re.findall(r'"(?:component |routes nav)(?:[^"\\]|\\.)*"',case)
            assert inputs
            calls=[]
            for text in inputs:
                if text.startswith('"routes') and 'component ' not in text:
                    value='concat!('+text+',r#"component A\n  view\n    text "a"\n"#)'
                else:
                    value=text
                calls.append('let _=crate::entry::compile('+value+');')
                if 'render=build activate=never' in text and 'component ' in text:
                    calls.append('let _=crate::entry::format('+value+');')
            push(prefix,'\n'.join(calls))
    for name,body in tests:
        src+='\nfn '+name+'(){\n'+body+'\n}\n'
    return [name for name,_ in tests],src

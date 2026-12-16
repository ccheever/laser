"""Submit later source cases even when the unmodified runtime assertion fails."""
import re
def probes(src,group):
    tests=[]
    def case(prefix):
        return src.split('fn '+prefix,1)[1].split('\n}',1)[0].split('{',1)[1]
    if group=='it/scroll_grows':
        loop=case('a_wrapper_that_grows').split('assert_eq!(flagged(body)')[0]
        tests.append(('probe_scrollers',loop+'''
            let _=flagged(body);
            let _=crate::entry::compile(&app(body));
        }'''))
    if group=='it/top_layer_inheritance':
        helper=src[src.index('fn hit_with('):src.index('let mut r = Runner::boot(')]
        src+='\n'+helper.replace('fn hit_with(', 'fn probe_hit(')+'''
            let _=crate::entry::compile(&source);
            None
        }
        '''
        for prefix in ['an_open_popover','a_modal_dialog']:
            body=case(prefix).replace('hit_with(', 'probe_hit(')
            expressions=re.findall(r'assert_eq!\(\s*(.*?)\.as_deref\(\)',body,re.S)
            assert len(expressions)==6
            setup='\n'.join(re.findall('    let (?:hidden|none) = .*?;',body))
            tests.append(('probe_'+prefix,body.split('assert_eq!')[0]+setup+'\n'+'\n'.join('let _='+x+';' for x in expressions)))
    if group=='it/transform_binding':
        body=case('dynamic_transform_values')
        tests.append(('probe_transforms',body.split('let (plan, warnings)')[0]+'''
            let _=crate::entry::compile_warned(source);
            let _=crate::entry::compile_warned(&source.replace("overflow=clipping", CLIP));
        }
        let relative = '''+body.split('let relative = ')[1].split('let (result, warnings)')[0]+'''
        let _=crate::entry::compile_warned(&relative);
        let choice = '''+body.split('let choice = ')[1].split('assert!')[0]+'''
        let _=crate::entry::compile_warned(&choice);
        '''))
    for name,body in tests:
        src+='\nfn '+name+'(){\n'+body+'\n}\n'
    return [name for name,_ in tests],src

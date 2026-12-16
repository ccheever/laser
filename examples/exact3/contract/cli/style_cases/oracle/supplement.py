"""Submit unvisited style source variants outside the failing runtime tests."""
import re
def probes(src,group):
    tests=[]
    def case(prefix):
        return src.split('fn '+prefix,1)[1].split('\n}',1)[0].split('{',1)[1]
    if group=='it/borders':
        a=case('a_longhand_list')
        tests.append(('probe_radius',a[a.index('for literal in'):]))
        b=case('two_value_shorthands_split')
        tests.append(('probe_shorthands',b.split('let s = style_of')[0].replace('let r = boot(', 'let _=crate::entry::compile(')+'}\n'+b[b.index('for (attr, says)'):]))
    if group=='it/styles':
        b=case('background_image_takes')
        tail=b[b.index('for (value, says)'):]
        body=tail[:tail.index('let hatch =')]
        for line in tail.splitlines():
            if ' = boot(' in line:
                body+='\nlet _=crate::entry::compile('+line.split(' = boot(')[1]
        tests.append(('probe_gradients',body))
    if group=='it/styles_rows':
        for name,loops in [('explicit_clear_intent',2),('a_class_choice_is',1)]:
            b=case(name)
            tests.append(('probe_'+name,b[:b.index('let plan =')]+'let _=crate::entry::compile(&src);'+'}'*loops))
        b=case('non_web_hosts_accept')
        tests.append(('probe_terminal',b[b.index('let plain ='):b.index('let render =')]+'''
            let _=crate::entry::compile_terminal(plain);
            let _=crate::entry::compile_terminal(&with_decl);
        '''))
    if group=='it/theme':
        b=case('an_overridden_role')
        plain=b.split('let plain = boot(')[1].split(');')[0]
        tests.append(('probe_plain','let _=crate::entry::compile('+plain+');'))
        b=case('white_on_an_accent')
        body='''macro_rules! query { ($expr:expr, $($args:tt)*) => {let _=$expr;}; }\n'''
        tests.append(('probe_contrast',body+b.replace('assert_eq!(', 'query!(').replace('assert!(', 'query!(')))
        for key in ['a_refused_candidate','an_unbound_resolve']:
            b=case(key)
            template=b.split('crate::entry::compile(')[1].split('\n            .unwrap()')[0]
            args=re.findall(r'run\("(#[0-9a-f]+)"\)',b)
            assert len(args)>=2
            tests.append(('probe_'+key,'for canvas in ['+','.join('"'+x+'"' for x in args)+'] {let _=crate::entry::compile('+template+';}'))
    for name,body in tests:
        src+='\nfn '+name+'(){\n'+body+'\n}\n'
    return [name for name,_ in tests],src

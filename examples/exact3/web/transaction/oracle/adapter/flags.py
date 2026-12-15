"""Marshal page, census and fact lanes. K performs the replay union."""
import re

def install(source):
    body=source.index('fn apply_output(')
    end=source.index('\n}',body)
    code=source[body:end]
    inputs=[]
    flags=[]
    stores=[]
    def field(name,value,wide=False):
        i=len(inputs)
        inputs.append(name)
        flags.append(value)
        return 'merged[%d]'%i+('' if wide else '!=0')
    def ordinary(m):
        name=m[1]
        stores.append(name+'='+field(name,m[2],name.endswith('.local_insets'))+';')
        return ''
    code=re.sub(r'    ((?:page|census)\.\w+) \|= (out\.\w+);\n',ordinary,code)
    a=code.index('    if out.emitted_press_haptic')
    def cell(name,value):
        dest='plan.facts.'+name
        stores.append(dest+'.set('+field(dest+'.get()','out.'+value,name=='local_insets')+');')
    cell('emitted_press_haptic','emitted_press_haptic')
    cell('container_units','container_units')
    for name,value in re.findall(r'\.set\(plan.facts\.(\w+)\.get\(\) \|\|? out\.(\w+)\);',code[a:]):
        cell(name,value)
    def vec(items):return '['+','.join('u32::from('+i+')' for i in items)+']'
    return source[:body]+code[:a]+'''
    plan.facts.expr_helpers.set(out.expr_helpers);
    let mut merged='''+vec(inputs)+''';
    assert!(transaction_k::web_transaction_merge_flags(&mut merged,&'''+vec(flags)+''').unwrap());
    '''+'\n    '.join(stores)+source[end:]

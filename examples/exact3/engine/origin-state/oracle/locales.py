import re
from folds import *
def prepare_time():
    source=(R/'engine/origin-state/src/time.rs').read_text().split('mod tests {')[1]
    inputs=[]
    for group in re.findall(r' in \[(.*?)\] \{',source,re.S):
        for row in re.findall(r'\((.*?)\)',group):
            fields=re.findall(r'"([^"]*)"',row)
            if len(fields)==2: inputs.append((fields[0],'',''))
            else: inputs.append(tuple(fields[:-1]))
    assert len(inputs)==16
    inputs += [('','EN_gb@latin','de_de'), ('ja@cyrillic','x','y'), ('sr_RS_more.UTF-8@latin','',''),('','fr_ca',''),('','C','fr_FR')]
    import json
    (ref/'locales.inc').write_text('&['+','.join('('+','.join(map(json.dumps,x))+')' for x in inputs)+']')
def time_tests():
    s='''fn os_check_locale(all,cat,lang,expected:Slice[u8],fallback:bool) -> bool:
	var buf:FixedArray[u8,128]=fixed_new()
	let which=os_category(all:,category:cat,lang:)
	var n:u32=0
	if which==1:
		n=os_locale(s:all,fallback:,edit dst:buf.as_mut_slice())
	else if which==2:
		n=os_locale(s:cat,fallback:,edit dst:buf.as_mut_slice())
	else:
		n=os_locale(s:lang,fallback:,edit dst:buf.as_mut_slice())
	let bytes=buf.as_slice()
	return n==expected.len and base_compare(a:bytes.take(n),b:expected)==0

pub fn test_os_wall() -> bool:
'''
    for line in (O/'wall.txt').read_text().splitlines():
        t,z,v=line.split()
        s+=f'\tif os_wall(epoch:{t},offset:{z})!={["false","true"][int(v)]}: return false\n'
    s+='\treturn true\n'
    for i,line in enumerate((O/'time.txt').read_text().splitlines()):
        op,x,*args=line.split()
        s+=f'\npub fn test_os_time_{i}() -> bool:\n'
        if op=='locale':
            c,l,a,b=args
            s+=f'\tif not os_check_locale(all:{x},cat:{c},lang:{l},expected:{a},fallback:true): return false\n\treturn os_check_locale(all:{x},cat:b"",lang:{l},expected:{b},fallback:false)\n'
        if op=='place':
            z,t,v=args
            s+=f'\treturn os_place(locale:{x},zone:{z},format:b"",seed:{t})=={v}\n'
        if op=='clock':s+=f'\treturn os_clock({x})=={args[0]}\n'
        if op=='field':s+=f'\tlet id=os_field(name:{x},empty:false)\n\tif id==5: return {args[0]}==0\n\treturn id=={args[0]}\n'
        if op=='seed':s+=f'\treturn os_seed(s:{x},present:true)=={args[0]}\n'
        if op=='launched':s+=f'\tvar c:FixedArray[u32,5]=fixed_new()\n\treturn os_launched(s:{x},edit cuts:c.as_mut_slice())=={args[0]}\n'
    return s+'\n'+(O/'time_limits.lsrk').read_text()
if __name__=='__main__':
    prepare_time()
    (S/'time_tests.lsrk').write_text(__import__('join').time_src()+time_tests())

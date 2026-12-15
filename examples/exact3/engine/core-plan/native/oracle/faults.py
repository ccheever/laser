"""Small projections keep each independent seed cheap to compile."""
from check import run, work, source, laser, suite, literal, word_suite
from join import dependencies
from vectors import policies, readers, fixtures
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

def mutations():
    groups=[
        (['words'],word_suite()[0],{
            'separator':('s[i]!=43','s[i]==43'), 'window':('s[0]==95','s[0]!=95'),
            'role':('b"alertdialog"','b"ALERTDIALOG"'), 'popover':('b"-popover"','b"+popover"'),
            'action':('b"hide"','b"show"'), 'root':('popover and not alert','popover and alert'),
            'close':('not commandfor and hide','commandfor and hide')}),
        (['words','tables','targets','scroll'],source(['oracle/private']),{
            'axes':('if code==0 or code>6:', 'if false:'),
            'round_neg':('n-0.5','n+0.5'),
            'product':('as_i64(basis)*as_i64(b)','as_i64(basis*%b)'),
            'points_max':('units<2147483648.0','units<=2147483648.0'),
            'calc_max':('wide>2147483647','wide>=2147483647'),
            'snap':('if axes!=0:', 'if true:'),'clamp':('not margin and length<0','margin and length<0'),
            'dispatch':('mask:active,bit:51','mask:active,bit:1'), 'bad_kind':('if kind!=1: return false','if kind!=1: return true')}),
        (['words','tables','targets','readers','admit'],readers(literal,suite)[0],{
            'minimum':('value<row[3]','value>row[3]'),
            'split_order':('row[1]==split[0]', 'row[1]!=split[0]'),
            'split':('if a!=b:', 'if a==b:'),
            'prefix':('if i>=bytes.len: return 0','if i>=bytes.len: return 1'),
            'sheet_mask':('(id==72 or id==266) and (mask&16)!=0','(id==72 or id==266) or (mask&16)!=0'),
            'content':('if n==5:', 'if n==4:'),'dialog':('b"auto visible hidden"','b"auto hidden visible"'),
            'absent_reader':('if not present: return 0\n\tvar value','if false: return 0\n\tvar value'),
            'publish':('if not present: return 0\n\t\t\tstatus','if false: return 0\n\t\t\tstatus'),
            'syntax':('if status==513:', 'if false:'),
            'disabled':('row.len<11 or disabled>7','row.len<11 and disabled>7'),
            'message_utf8':('if base_validate(word)!=as_u64(word.len): return 0','if false: return 0'),
            'field':('row[10]=disabled','row[10]=0'),'admit':('not appkit and cp_native','appkit and cp_native'),
            'command':('if target.len==0:','if target.len!=0:'),'effect':('if interactive==0:', 'if interactive==1:')}),
        (['words','tables','presentation','nodes','readers','admit'],
         policies(literal,suite)[0]+fixtures(literal,suite)[0],{
            'selection':('if stdlib and (cp_presentation','if not stdlib and (cp_presentation'),
            'sheet':('if not uikit or not dialog','if uikit or not dialog'),
            'half_turn':('153-e','152-e'),
            'delay_overflow':(' or not sc_finite(delay)',''),
            'bezier_y2':('(i==1 or i==3)','i==1'),
            'odd_stack':('size%2!=0 or size/2!=arg','size/2!=arg'),
            'timing':('row[at+1]=f32_to_bits(delay)','row[at+1]=f32_to_bits(duration)'),
            'rotation':('f32_from_bits(z)<0.0','f32_from_bits(z)>0.0'),
            'drag':('if found!=0 or (photo','if found==0 or (photo'),
            'dataset':('aux-arg==13','aux-arg==14'),
            'parent':('nodes[at]>=n','nodes[at]>n'), 'pop':('if size!=0: size-=1','if false: size-=1'),
            'flags':('nodes[at+5]>2: return false','nodes[at+5]>2: return true'),
            'terminal':('if op==40 or op==41 or op==35 or op==34 or op==42 or op==54 or op==55:', 'if false:'),
            'request':('if not direct: return 3','if direct: return 3'),
            'next':('if mode==1: wanted=219','if mode==0: wanted=219'),
            'declaration_width':('declarations.len%7!=0 or not','declarations.len%7!=0 and not'),
            'reset':('for i in 0..<words: rows[i]=0','for i in 0..<words: rows[i]=1'),
            'pan':('event:91','event:90')})]
    pending=[]
    for files,tests,changes in groups:
        src=source(files)
        deps=Path('../types.lsrk').read_text()+'\n'+dependencies(src)
        for seed,(before,after) in changes.items():
            assert src.count(before)==1,seed
            directory=work/('fault_'+seed)
            directory.mkdir()
            (directory/'fault.lsrk').write_text(deps+src.replace(before,after)+tests)
            pending.append((seed,directory))
    def check_one(item):
        seed,directory=item
        run(2,laser,'test','fault.lsrk',cwd=directory,refusal=True,mutation=seed)
    with ThreadPoolExecutor(max_workers=2) as pool:
        list(pool.map(check_one,pending))

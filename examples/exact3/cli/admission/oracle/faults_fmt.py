from batch import refuse

def mutations(run,body,tests):
    outcomes=[
        ('foreign location','if span==~0:', 'if false:', 'fmt_107'),
        ('line zero','if line==0: return ~0', 'if line==0: return 0', 'fmt_108'),
        ('past last line','if start==s.len: return ~0','if start==s.len: return 0','fmt_109'),
        ('same file','or xcli_f_path(a: file, b: path)','and xcli_f_path(a: file, b: path)','fmt_106'),
        ('target','b"app.contract"','b"app.contracT"','fmt_96'),
        ('canonical flag','x: info[2])','x: 0)','fmt_103'),
        ('read failure','b"cannot read ','b"cannot Read ','fmt_0'),
        ('write failure','b"cannot write ','b"cannot Write ','fmt_102'),
        ('write request','not show and phase==2','not show and phase==1','fmt_101'),
        ('check first','not check and info[4]!=0','info[4]!=0','fmt_91'),
        ('formatted bytes','s: formatted): return -1','s: target): return -1','fmt_90'),
        ('unchanged','b": unchanged"','b": Unchanged"','fmt_8'),
        ('canonical fix','b"--canonical "','b"--canonical!"','fmt_93'),
        ('whole revision','bytes: src','bytes: formatted','fmt_89'),
        ('error id','x: id.len+2','x: id.len+1','fmt_57'),
        ('range','if col>0: lo+=as_u64(col)-1','if col>0: lo+=as_u64(col)-2','fmt_57'),
    ]
    writes=[
        ('skip metadata','var op=prior+1','var op=prior+2','atomic_0'),
        ('exclusive name','b".exact-fmt."','b".exact-FMT."','atomic_0'),
        ('empty write','written==length: op=4','written==length: op=3','atomic_1'),
        ('retry','reply==1:','reply==2:','atomic_2'),
        ('interrupted','reply==2: op=3','reply==2: op=4','atomic_3'),
        ('short write','written<length: op=3','written<length: op=4','atomic_3'),
        ('write zero','result=3','result=1','atomic_4'),
        ('first error','failure=prior','failure=0','atomic_8'),
        ('sync','else: op=6','else: op=7','atomic_9'),
        ('cleanup','prior==7: op=8','prior==7: op=0','atomic_10'),
        ('exhausted','attempt==999','attempt==998','atomic_11'),
        ('final name','attempt+=1','attempt+=2','atomic_12'),
    ]
    return (refuse(run,body,tests,['fmt'],outcomes,6,'admission')+
            refuse(run,body,tests,['atomic'],writes,12,'admission'))

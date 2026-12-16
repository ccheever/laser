from batch import refuse

def mutations(run,body,tests):
    seeds=[
        ('kebab spelling','if c==95: c=45','if c==95: c=95','alias'),
        ('hyphen prefix','return start!=0','return start==0','alias'),
        ('absolute prefix','(cwd[0]==47)!=root','(cwd[0]==47)==root','path_60'),
        ('root alone','if root: end=1','if root: end=0','path_3'),
        ('current directory','if cwd.len==0:','if cwd.len==1:','path_15'),
        ('mismatched path','i-lo!=j-start','i-lo==j-start','path_60'),
        ('component separator','start: j)','start: cwd.len)','path_60'),
        ('consume prefix','if got==0: return -3','if got==0: return 0','path_50'),
        ('first remaining','if begin==path.len','if begin!=path.len','path_59'),
        ('unchanged interior','end=i','end=path.len','path_59'),
        ('lookup base','phase==1: return -4','phase==1: return -3','reply_0'),
        ('canonical file','if phase==2:','if phase==4:','reply_1'),
        ('failed lookup','phase!=3: return -2','phase!=2: return -2','reply_3'),
        ('preserve label','s: original)','s: path)','reply_4'),
        ('style vocabulary','b"styles"','b"props"','key_1398'),
        ('property vocabulary','b"props"','b"styles"','key_821'),
        ('fold case','sc_ci(a: name','sc_eq(a: name','key_293'),
        ('exact style','sc_eq(a: name,b: word) or','sc_eq(a: name,b: word) and','key_1214'),
        ('missing property','return SC_NONE','return 0','key_865'),
        ('missing line','if span==~0','if span!=~0','span_0'),
        ('end bound','end_col: last','end_col: col','span_10'),
        ('exact destination','if p>d.len','if p>=d.len','span_1'),
    ]
    return refuse(run,body,tests,['paths'],[(k,a,b,'path_'+case) for k,a,b,case in seeds],10,'admission')

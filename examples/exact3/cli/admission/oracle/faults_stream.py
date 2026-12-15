from batch import refuse

def mutations(run,body,tests):
    reading=[
        ('exact empty read','if p>d.len: return -1\n\tst[0]=2','if p>=d.len: return -1\n\tst[0]=2','exact_read'),
        ('limit','else if n>limit:', 'else if n>=limit:', 'read_5'),
        ('bound text','b" byte limit"', 'b" byte limits"','read_9'),
        ('incomplete','b"incomplete utf-8', 'b"complete utf-8','read_17'),
        ('bad sequence','bits: size)', 'bits: size+1)','read_26'),
        ('initial request','next=limit-n+1','next=limit-n','read_0'),
        ('overlay host','b"web"','b"Web"','mode_5'),
        ('conflicting modes','1..<5:', '1..<4:','mode_10'),
        ('tree-sitter','flags[3]!=0: mode=2','flags[3]!=0: mode=1','mode_15'),
        ('stdin-as','s: alias)', 's: target)','mode_2'),
        ('default entry','b"app.contract"', 'b"entry.contract"','mode_0'),
        ('termination warning','b"lower-termination-bound"', 'b"Lower-termination-bound"','id_7'),
        ('analyzer id','b"analyze-read-after-assign"', 'b"Analyze-read-after-assign"','id_2'),
    ]
    buffers=[
        ('same length key','n==6 and tmp.eq_at','n==6 or tmp.eq_at','buffers_54'),
        ('trailing input','if base_pull(s:, edit state: st.as_mut_slice())!=0:','if false:','buffers_55'),
        ('duplicate scratch','if n<0: return -1','if n<0: return -2','short_duplicate'),
        ('buffers key','b"buffers"','b"bufferS"','buffers_53'),
        ('array set','else if top!=1:', 'else if top!=2:', 'buffers_2'),
        ('path key','n==4 and tmp.eq_at', 'n==5 and tmp.eq_at','buffers_0'),
        ('source key','n==6 and tmp.eq_at', 'n==7 and tmp.eq_at','buffers_52'),
        ('escaped keys','start: source,','start: path,','buffers_53'),
        ('ordered count','count+=1','count+=2','buffers_1'),
        ('source position','else if key==3: source=st[3]', 'else if key==3: source=path','buffers_0'),
        ('suffix only','end-as_u32(last>>32)<=9','end-as_u32(last>>32)<9','path_27'),
        ('case sensitive','b".contract"', 'b".Contract"', 'path_0'),
        ('raw identity','written: path', 'written: cwd','path_0'),
        ('publish source','edit p:, x: 2)', 'edit p:, x: 1)','path_34'),
        ('duplicate path','Duplicate Contract buffer','Duplicate buffer','path_1'),
    ]
    def check(module,seeds):
        cases=[(label,a,b,'editor_'+case) for label,a,b,case in seeds]
        return refuse(run,body,tests,[module],cases,12,'admission')
    return check('check',reading)+check('overlays',buffers)

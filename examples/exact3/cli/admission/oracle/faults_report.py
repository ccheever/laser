from batch import refuse

def mutations(run,body,tests):
    seeds=[
        ('short object','hole.len<6','hole.len<5','short_object'),
        ('minimum object','hole.len<6','hole.len<=6','min_object'),
        ('generic warning','tag==0 or tag==2','tag==0 or tag==3','issue_33'),
        ('generic error','tag==0 or tag==2','tag==1 or tag==2','issue_0'),
        ('hole marker','s: b"?"','s: b"!"','issue_2'),
        ('hole column','x: pos[1]','x: pos[2]','issue_2'),
        ('hole line','x: pos[0]','x: pos[2]','issue_2'),
        ('range without source','if info[4]!=0','if info[4]==0','issue_0'),
        ('omit range','if info[4]!=0','if info[4]==0','issue_32'),
        ('explain command','s: b"explain"','s: b"help"','issue_32'),
        ('edit request','if info[5]!=0','if info[5]==0','issue_8'),
        ('actual value','s: b"["','s: b"("','issue_0'),
        ('title','Explain ','Show ','issue_1'),
        ('message line','line: as_u64(info[0])','line: as_u64(info[1])','issue_32'),
        ('preview','if strict: return 1','if strict: return 5','platform_1'),
        ('compiler failure','if not ok: return 0','if ok: return 0','platform_6'),
        ('ios host','b"ios")==0: return 2','b"ios")==0: return 3','platform_8'),
        ('web host','b"web")==0: return 6','b"web")==0: return 5','platform_4'),
        ('target range','if ranged: xcli_r_location','if not ranged: xcli_r_location','target_2'),
        ('target count','if error: xcli_p_u','if not error: xcli_p_u','target_0'),
        ('success label','s: b": ok"','s: b": done"','final_0'),
        ('success warnings','if ok and not findings','if ok and findings','final_3'),
        ('holes separator','separator: 44','separator: 45','final_8'),
        ('line separator','separator: 10','separator: 32','final_9'),
        ('final count','value: errors','value: 0','final_2'),
        ('empty host','if present:','if not present:','final_60'),
    ]
    return refuse(run,body,tests,['report'],[(k,a,b,'report_'+case) for k,a,b,case in seeds],8,'admission')

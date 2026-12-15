"""Exercise both module controllers, templates and manifest transformation."""
from batch import refuse

def mutations(run,body,tests):
    changes={
        'module':[
            ('app argument','if specified:','if false:','explicit'),
            ('failure space','if p>tmp.len: return -1','if p>tmp.len: return -2','short_reason'),
            ('Swift class space','if n<0: return n','if n<0: return -2','short_names'),
            ('Kotlin package space','if m<0: return m','if m<0: return -2','short_names'),
            ('file count check','files.len<4 or files.read_u32_le','files.len<4 and files.read_u32_le','packet'),
            ('last body header','start=ms_end(s: files,p: end)','start=end','packet'),
            ('body length','if start==0: return -2','if start==0: return -1','packet'),
            ('inspect host','mode=4','mode=3','arg_56'),
            ('inspect refusal','No app-owned provider','No app provider','arg_52'),
            ('new with receipt','receipt or base_compare','false or base_compare','arg_50'),
            ('manifest prefix','s: b"app.json: "','s: b"manifest: "','failure_6'),
            ('module path','s: b"modules/"','s: b"module/"','failure_18'),
            ('web filename','web/index.mjs','web/index.js','files_0'),
            ('swift template','final class','public class','files_1'),
            ('android template','suspend fun','fun','files_3'),
            ('creation message','Created local/','Created app/','files_0'),
        ],
        'manifest':[
            ('exact header','if d.len<4:','if d.len<=4:','header'),
            ('invalid slug segment','segments: true','segments: false','segment'),
            ('short pretty output','if n<0: return n','if n<0: return 0','pretty_space'),
            ('top level','Expected an object','Expected a map','manifest_28'),
            ('escaped duplicate','state[1]==1','state[1]==2','manifest_18'),
            ('nested duplicate','state[1]==1 and','state[1]>=1 and','manifest_19'),
            ('object duplicate','key: package)!=0','key: package)==0','manifest_16'),
            ('null packages','value[0]!=110','value[0]!=111','manifest_10'),
            ('bad packages','an array or object','an object','manifest_13'),
            ('array separator','end-start>2','end-start>200','manifest_8'),
            ('object insertion','if mode==2:','if mode==3:','manifest_9'),
            ('line ending','d[4+as_u32(n)]=10','d[4+as_u32(n)]=13','manifest_0'),
        ],
        'starter':[
            ('nonwrite count','count!=0 and (not writing or reply!=0 or count>st[3])','false','bad_count'),
            ('error count','not writing or reply!=0 or count>st[3]','not writing or count>st[3]','bad_count'),
            ('excess count','count>st[3]','count>st[3]+1','bad_count'),
            ('existing directory','reply==0: op=8','reply==0: op=7','steps_1'),
            ('manifest short write','remaining!=0: op=prior','remaining==0: op=prior','steps_0'),
            ('starter interrupt','reply==3: op=prior','reply==3: op=20','steps_8'),
            ('file close','prior==15: op=16','prior==15: op=19','steps_7'),
            ('guard reread','observed)!=0','observed)==0','steps_2'),
            ('cleanup failure','prior==19:','prior==190:','steps_2'),
            ('symlink error','regular app.json','plain app.json','steps_3'),
            ('reserve failure','prior==12: prefix=2','prior==12: prefix=1','steps_20'),
            ('final file','file<4','file<3','steps_0'),
        ],
        'inspect':[
            ('scheme','if not xcli_m_field(row:,edit at:,edit d:,edit p:): return false\n\t\t\t\txcli_p_b','if false: return false\n\t\t\t\txcli_p_b','route'),
            ('empty suffix','hi-lo>=8','hi-lo>8','links'),
            ('multiple links','comma=true','comma=false','links'),
            ('empty receipt','prior==1 and size==0','prior==1 and size!=0','empty_receipt'),
            ('empty selection','No local packages','No packages','inspect_0'),
            ('web receipt','pinned in','included in','inspect_1'),
            ('absent directory','Missing receipt','Missing output','inspect_16'),
            ('receipt output','Wrote ','Saved ','inspect_3'),
            ('link prefix','lo+1,b"local/"','lo+1,b"other/"','inspect_17'),
            ('link message','selected by','chosen by','inspect_17'),
            ('retry receipt','reply==2: op=2','reply==2: op=3','receipt_1'),
            ('unpublished receipt','else: op=4','else: op=0','receipt_4'),
            ('receipt zero write','reply==0: st[2]=4','reply==0: st[2]=3','receipt_5'),
        ],
    }
    labels=[]
    for source,seeds in changes.items():
        cases=[(k,a,b,'module_'+case) for k,a,b,case in seeds]
        labels.extend(refuse(run,body,tests,[source],cases,9,'admission'))
    return labels

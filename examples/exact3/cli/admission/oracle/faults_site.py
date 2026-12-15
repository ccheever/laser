from batch import refuse

def mutations(run,body,tests):
    seeds=[
        ('missing host style prefix','if i==0: return false','if false: return false','missing_host'),
        ('override','ranged and not explicit','not ranged and not explicit','missing_148'),
        ('host hint','else if present:\n\t\txcli_a_hint','else if not present:\n\t\txcli_a_hint','missing_1'),
        ('single','count!=1: xcli_p_b','count!=0: xcli_p_b','missing_0'),
        ('unsigned','is_signed: false','is_signed: true','missing_3'),
        ('field sizing','desired line count','desired word count','missing_4'),
        ('control size','default size','default style','missing_8'),
        ('awake','screen awake','screen asleep','missing_12'),
        ('orientation','orientation policy','orientation setting','missing_16'),
        ('list advice','mask=mask<<1','mask=mask<<2','missing_20'),
        ('svg root','Wrap the root','Wrap the start','missing_148'),
        ('missing repair','s: b"; fix: "','s: b"; repair: "','missing_1'),
        ('host name','s: b" host does','s: b" does','missing_0'),
        ('plus sign','key[i]==43','key[i]==45','style_2'),
        ('numeric limit','digit>5','digit>4','style_3'),
        ('overflow','value>1844674407370955161','value>=1844674407370955161','style_3'),
        ('style delimiter','return i+7','return i+6','style_0'),
        ('singleton','count!=1: return false','count!=2: return false','duplicate_0'),
        ('style prefix','b"value."','b"VALUE."','duplicate_15'),
        ('equal ranges','b: other)==0','b: other)!=0','duplicate_1'),
        ('no range','s: b" ("','s: b" ["','finding_0'),
        ('file order','return cmp<0','return cmp>0','finding_3'),
        ('byte start','rows[a+2]<rows[b+2]','rows[a+2]>rows[b+2]','finding_4'),
        ('byte end','rows[a+3]<rows[b+3]','rows[a+3]>rows[b+3]','finding_5'),
        ('related','Another authored use','Another use','finding_2'),
    ]
    return refuse(run,body,tests,['admit'],[(k,a,b,'site_'+case) for k,a,b,case in seeds],8,'admission')

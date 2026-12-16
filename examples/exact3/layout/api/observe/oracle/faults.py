from work import *
seeds=[
    ('M3 zero parent run','(row[3]==0 or above_id==0 or above_epoch!=epoch)','(above_id==0 or above_epoch!=epoch)'),
    ('M7 resumed budget','if i>c[3]: c[3]=i\n\t\tc[6]=256\n\t\tc[7]=LA_OBS_MAX','if i>c[3]: c[3]=i\n\t\tc[6]=255\n\t\tc[7]=LA_OBS_MAX'),
    ('M12 isolated fragment','(e[21]==id or e[23]==id)','(e[21]==id)'),
    ('live overlay insertion','t[child+1]=key','t[child+1]=0'),
    ('live overlapping retained ranges','if c[8]==0 and (at==0 or t[at+1]>=c[0]):','if c[8]==0 and c[0]<=c[3] and (at==0 or t[at+1]>=c[0]):'),
    ('skip bookmark exchange','code=la_saved_exchange(edit slots:, edit words:, slot: local, node: key, take: false, edit mark:)','code=1'),
    ('replace bookmark serial','reply[1]=mark.serial','reply[1]=0'),
    ('skip range edit','if not la_saved_dirty(edit slots:, edit words:, slot: local, node: key, first: a, end: b): return 4','if op!=2 and not la_saved_dirty(edit slots:, edit words:, slot: local, node: key, first: a, end: b): return 4'),
    ('replace ordered child','dst[i]=cursor.child','dst[i]=0'),
    ('skip page publication','image[at+2+j]=words.at(row.start+j)','image[at+2+j]=0'),
    ('forget freed slot','image[1]=handle','image[1]=0'),
    ('return wrong overlay','reply[4]=as_u64(mark.overlay)','reply[4]=0'),
    ('ordered overlay view','keys[i]=t[p+1]','keys[i]=t[p+2]'),
    ('wide literal offset','plan[at]=pos+%plan[0]','plan[at]=pos'),
    ('left window edge','dst[i]=s[from+i]','dst[i]=s[i]'),
    ('accepted layout identity','if e[1]==0 and row[13]!=(LA_OBS_SOME|e[9]): return false',''),
    ('pending standing clamp','if row[11]>as_u64(keep): row[11]=as_u64(keep)',''),
    ('intrinsic flags','for k in 0..<9:\n\t\tif row[at+k]!=e[k]', 'for k in 0..<8:\n\t\tif row[at+k]!=e[k]'),
    ('idle without exceptions','return reason==0 or (allowed&','return (allowed&'),
    ('radix prefix','((sample^key)>>1)>=mask','((sample^key)>>1)>mask'),
    ('parent wrapper','b"Some(")\n\t\tlet _=la_obs_node_text','b"none(")\n\t\tlet _=la_obs_node_text'),
    ('intrinsic wrapper','b"Intrinsic(IntrinsicAnswer { input: "','b"Intrinsic(Answer { input: "'),
    ('wide suffix','c[8]==0 and','c[8]!=0 and'),
    ('owner sort','mask: u32=2147483648','mask: u32=1073741824'),
    ('overlay chunk width','let chunk=i/32','let chunk=i/64'),
    ('reference order','counts[item*2-2]>=counts[item*2]','counts[item*2-2]>counts[item*2]'),
    ('overlapping retained ranges','phase==0 and (at==values.len','c[0]<=c[3] and phase==0 and (at==values.len'),
    ('wide endpoint','if start<r[0]','if start>r[0]'),
    ('missing frame','if entering: return 1','if entering: return 2'),
    ('dirty range successor','r[1]=index+%1','r[1]=index'),
    ('question span','r[13]>remaining','r[13]>7'),
    ('UTF-8 span','4294967295)<=as_u64(bytes)','4294967295)<as_u64(bytes)'),
    ('resume range','first: c[0], end: c[1]','first: c[1], end: c[0]'),
    ('mismatch message','b" differs from fresh "','b" differs from stale "'),
    ('refusal message','b"fresh sizing refusal "','b"fresh sizing error "'),
    ('transaction eligibility','if e[26]==1: ops[0]=2','if e[26]!=0: ops[0]=2'),
    ('clone or prefix','return len==old','return len!=old'),
    ('button sizing','(style[0]>>32)==as_u64(LA_LEAF_SIZING_BUTTON)','(style[0]>>32)!=as_u64(LA_LEAF_SIZING_BUTTON)'),
    ('reference diagnosis','expected==held','expected!=held'),
    ('queued releases','queued: m[28]','queued: m[1]'),
    ('transaction flags','flag: m[15]','flag: m[22]'),
    ('table ordering','rows[other]<rows[p]','rows[other]>rows[p]'),
    ('duplicate holds','id: questions[q+2]','id: 0'),
    ('short write','dst.len-start','dst.len-start-1'),

    ('saved child serial','row[4]==serial','row[4]!=serial'),
    ('fresh question epoch','c[4]=epoch','c[4]=1'),
    ('fresh refusal','if reply==3: return 3','if reply==3: return 2'),
    ('fresh release','c[6]=LA_OBS_SOME|value','c[6]=LA_OBS_SOME|c[5]'),

    ('overlay charge','if chunk!=c[7]: cost=5','if chunk!=c[7]: cost=1'),
    ('yield resume','c[5]=i+1\n\treturn 2','c[5]=i+2\n\treturn 2'),
    ('mark mismatch','run!=serial or space!=asked or first==LA_OBS_MAX','run==serial or space!=asked or first==LA_OBS_MAX'),
    ('ancestry checkpoint','walked[0]!=64','walked[0]!=63'),
    ('previous child','row[9]!=0 or row[8]!=0','row[9]!=0 and row[8]!=0'),
    ('abandon suspended frame','if waiting: return 2\n\treturn 1','if waiting: return 1\n\treturn 1'),
    ('leaf membership','available==la_obs_flag','available!=la_obs_flag'),
    ('set insertion','values[i]=values[i-1]','values[i]=values[i]'),

    ('standing prefix','row[11]=as_u64(boundary+1)','row[11]=as_u64(boundary)'),
    ('pending match','prefix+1==n','prefix==n'),
    ('question ceiling','n==LA_OBS_LIMIT','n==5'),
    ('clone serial','row[6]=0','row[6]=1'),
    ('release space','action: 3, id: q','action: 1, id: q'),
    ('edge visibility','i<17 and not edges','i<16 and not edges'),
    ('overflow axis','i==3 or i==5','i==4 or i==5'),

    ('commit precedence','flags&1)','flags&2)'),
    ('applying writes','flags&192','flags&128'),
    ('allowed set','allowed&','allowed|'),
    ('turn guard','unfinished(flags)==5','unfinished(flags)==4'),
]
def faults(src):
    result=[]
    for name,a,b in seeds:
        assert src.count(a)==1,(name,a,src.count(a))
        path=OUT/'fault.lsrk'
        path.write_text(src.replace(a,b,1))
        env=dict(os.environ)
        if os.uname().sysname=='Darwin':env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
        p=subprocess.run([LASER,'test',path,'--json'],env=env,cwd=OUT,capture_output=True,text=True)
        if not p.returncode or '"failed"' not in p.stdout or not json.loads(p.stdout)['failed']:
            raise AssertionError((name,p.stdout[-700:],p.stderr[-700:]))
        result.append(name)
    return result

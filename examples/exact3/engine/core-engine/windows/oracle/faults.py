"""Exact fault sites complement kmutate's seeded sample."""
from mutation import focused

sites = {
    'wake': [('dispatch after close','return not ce_window_waker_is_closed','return ce_window_waker_is_closed')],
    'registry': [
        ('origin included','ce_windows_sid(rows:, slot:)!=origin','ce_windows_sid(rows:, slot:)==origin'),
        ('inverted lookup','key<sid','key>sid'),
        ('epoch wraps','if header[1]!=18446744073709551615: header[1]=header[1]+1','header[1]=header[1]+%1'),
        ('skip query validation',' or base_validate(target)!=as_u64(target.len)',''),
        ('wrap row length','need>4294967295 or ',''),
        ('miss row doubling','need<=2147483647','need<2147483647'),
        ('miss pool doubling','bytes<=2147483647','bytes<2147483647'),
        ('remove past run','p+1<end and','p+1<=end and'),
        ('wrong pool offset','offset: as_u32(span)-1','offset: as_u32(span)'),
        ('ignore pool bounds','offset>src.len or needle.len>src.len-offset','offset>src.len'),
        ('keep high water','if live<=allocated/4:', 'if live<allocated/4:'),
        ('underallocate','cells=need*2','cells=need'),
        ('empty span overflows','if length==0: return 1','if length==0: return as_u64(used)+1'),
        ('drop empty target','if span!=0 and','if as_u32(span>>32)!=0 and')],
    'digest':[('FNV separator','h:, x: 255','h:, x: 254'),('skip guards','section==3','section==4')],
    'snapshot':[
        ('bad signature','src.eq_at(0,b"EXNV")','src.eq_at(0,b"EXNW")'),
        ('accept invalid text','if base_validate(src.tail(c.pos).take(n))!=x:', 'if false:'),
        ('lose last key','words[write_at-1]=value','words[write_at-1]=key'),
        ('accept suffix','if c.pos!=src.len:', 'if false:'),
        ('corrupt high bits','src.read_u32_le(at+4)','src.read_u32_le(at)'),
        ('write big endian','number>>(j*8)','number>>((width-j-1)*8)')],
    'bounds':[
        ('wrong breakpoint','hx+hw<vp','hx+hw<=vp'),
        ('reject exact unit','n>=1.0','n>1.0'),
        ('accept unchanged commit','changed and advanced','changed or advanced')],
    'effects':[
        ('miss stale request','f[0]!=serial','false'),
        ('wake under lock','if op==16:\n\t\tf[10]=value','if op==16:\n\t\tf[10]=value\n\t\tif value!=0: return CE_WINDOWS_OP_SAMPLE'),
        ('skip release','return CE_WINDOWS_OP_DROP_LEASE','return CE_WINDOWS_OP_RELEASE'),
        ('apply without hold','if verdict==7:', 'if verdict==8:'),
        ('lose first error','if f[12]==0: f[12]=failure','if failure!=0: f[12]=failure'),
        ('early close','if op==21 and value!=0:', 'if op==21:')],
    'window':[
        ('lose equal epoch','issued[i]>=epoch','issued[i]>epoch'),
        ('close primary','not primary and guarded','primary and guarded'),
        ('skip guard','if guard==1: return 7','if guard==1: return 6'),
        ('accept old schema','schema!=CE_NAV_SNAPSHOT_SCHEMA','schema==CE_NAV_SNAPSHOT_SCHEMA'),
        ('double intent','return count','return count+1'),
        ('early target','routes and has_url','routes or has_url')]
}

def run(check, names=None):
    refused=[]
    for group,items in sites.items():
        if names and group not in names: continue
        source=focused(group)
        path=check.tmp/('fault_'+group+'.lsrk')
        path.write_text(source)
        check.run(check.laser,'test',path)
        for title,a,b in items:
            assert source.count(a)==1,(title,source.count(a))
            path.write_text(source.replace(a,b))
            check.run(check.laser,'test',path,reject=True)
            print("refused",title,flush=True)
            refused.append(title)
    return refused

import shutil
import live as server


def stage(root,w,oracle):
    src=root/'cli/src/ops/dev/server.rs'
    copy=w/'server_copy.rs'
    shutil.copy(src,copy)
    server.install(oracle,copy)
    for name,source,slot,last in [('old',src,'fn read_routes(','fn allowed_host('),
                                  ('ad',copy,'use crate::bridge::library','fn parse_request(')]:
        s=source.read_text()
        defs=s[s.index('const IO_TIMEOUT'):s.index('pub struct BuildOutcome')]
        defs+=s[s.index(slot):s.index('struct ConnectionGuard')]
        defs+=s[s.index(last):]
        (w/(name+'_serve.rs')).write_text(defs.replace('struct ActiveState {','pub(super) struct ActiveState {'))
    for path in ['asset_cases.rs','handle.rs']:shutil.copy(oracle/path,w)


def compare(run,w,oracle):
    stage(run.tree,w,oracle)
    run.link(w/'asset_cases.rs','asset_cases','-L','.','-lstatic=manual',crates=['serde','tempfile','exact_location'])
    return int(run.run(w/'asset_cases'))


def replay(oracle):
    from replay import lit
    tests=(oracle/'asset_tests.lsrk').read_text()
    def test(name,call):
        nonlocal tests
        tests+=f'pub fn test_xcli_assets_{name}() -> bool:\n\treturn {call}\n'
    def asset(key,name='a',plan='1234567',want='a',fail=99,link=99,regular=True,meta=1,read=1,root='/site',path='/site/a'):
        test(key,f'xda_test(name: {lit(name)},plan: {lit(plan)},want: {lit(want)},reject_at: {fail},link: {link},regular: {str(regular).lower()},meta: {meta},read: {read},root: {lit(root)},path: {lit(path)})')
    asset('basic')
    asset('walk','./a//./β/c/','122234567','aβc')
    asset('parent','a/../b','120')
    for i,name in enumerate(['/a','.', '', './','..']):asset('no'+str(i),name,'10','')
    asset('windows','a\\b','0','')
    asset('zero','a\0b','0','')
    asset('link',plan='120',link=2)
    asset('dir',plan='123450',regular=False)
    asset('prefix',plan='1230',path='/site2/a')
    asset('shorter',plan='1230',path='/s')
    asset('other',plan='1230',path='/off/a')
    asset('slash',root='/',path='/a')
    asset('large',plan='123450',meta=33554433)
    asset('limit',meta=33554432,read=33554432)
    asset('grew',plan='1234560',read=33554433)
    for i in range(1,7):asset('fail'+str(i),plan='123456'[:i]+'0',fail=i,want='a' if i>1 else '')
    def resolve(key,plan,expected,last=200,raw='/a?q',found=False,redirect=False,doc=False,hit=0,status=0):
        test(key,f'xda_resolve(raw: {lit(raw)},plan: {lit(plan)},found: {str(found).lower()},redirect: {str(redirect).lower()},doc: {str(doc).lower()},hit: {hit},status: {status},last: {last},want: {lit(expected)})')
    resolve('route','129','/a',308,found=True,redirect=True,doc=True,hit=2)
    resolve('custom','129','/a',301,found=True,redirect=True,hit=2,status=302)
    resolve('broken','1248','/aa',found=True,redirect=True,doc=True,hit=4,status=302)
    resolve('mapped','138','/a',201,found=True,doc=True,hit=3,status=202)
    resolve('missing','13458','/aaa/index.html',found=True,doc=True,hit=5,status=402)
    resolve('root','148','/index.html',raw='/',hit=4)
    resolve('directory','1458','//a//a//a/index.html',raw='//a//?b',hit=5)
    resolve('file404','14568','/aaa/index.html404.html',404,hit=6)
    resolve('body404','14567','/aaa/index.html404.html<!doctype html><html><body><h1>404 Not Found</h1></body></html>',404)
    def serve(key,plan,status,mime=13,msg='',method='GET',raw='/',loc=None,code=200,kind=1,ok=True,stage=2):
        test(key,f'xda_serve(method: {lit(method)},raw: {lit(raw)},loc: {lit(loc or "")},plan: {lit(plan)},code: {code},kind: {kind},stage: {stage},ok: {str(ok).lower()},redirect: {str(loc is not None).lower()},status: {status},mime: {mime},head: {int((method=="HEAD" and ok) or plan.endswith("7"))},msg: {lit(msg)})')
    serve('read','3',431,ok=False,code=431)
    serve('post','4',405,method='POST',msg='Method Not Allowed')
    serve('lock','10',0,stage=3)
    serve('version','15',200,stage=1,method='HEAD',raw='/__exact_dev/version?f')
    serve('failure','16',500,1,stage=1)
    serve('building','14',503,stage=0,msg='Building...')
    serve('bad','124',500,loc='x\ny',msg='Invalid redirect location')
    serve('redirect','127',308,loc='next',code=308)
    serve('html','129',404,1,code=404)
    serve('css','128',200,3,method='HEAD',kind=3)
    return tests


def mutations(run,batch,body,tests):
    seeds=[
        ('nul','name[i]==0','name[i]==10','zero'),
        ('dot','b-a==2','b-a==3','parent'),
        ('segment','st[1]=a','st[1]=b','walk'),
        ('symlink','if op==2 and special','if op==2 and not special','link'),
        ('directory','if not special or size','if special or size','dir'),
        ('metadata','size>33554432','size>=33554432','limit'),
        ('read','size<=33554432','size<33554432','limit'),
        ('length','st[5]=33554433','st[5]=33554432','basic'),
        ('prefix','path[root.len]!=47','path[root.len]==47','prefix'),
        ('index','if start==end','if start!=end','root'),
        ('trim','raw[b-1]==47','raw[b-1]!=47','directory'),
        ('status','st[1]=308','st[1]=307','route'),
        ('redirect','if ok and redirect','if ok and not redirect','custom'),
        ('fallback','next==5,edit d:', 'next==4,edit d:','missing'),
        ('missing','b"404.html"','b"403.html"','file404'),
        ('quiet','if not ok: return 0','if ok: return 0','lock'),
        ('head','b"HEAD"','b"head"','css'),
        ('method','b"GET"','b"POST"','post'),
        ('revision','b"/__exact_dev/version"','b"/version"','version'),
        ('diagnostics','if failed:', 'if not failed:','failure'),
        ('building','st[0]=503','st[0]=500','building'),
        ('location','if not xds_location(loc: location)','if xds_location(loc: location)','bad'),
        ('reload','if kind==1: return 9','if kind==2: return 9','html')]
    return batch.refuse(run,body,tests,['assets','serve'],[(a,b,c,'assets_'+d) for a,b,c,d in seeds],5,'dev')

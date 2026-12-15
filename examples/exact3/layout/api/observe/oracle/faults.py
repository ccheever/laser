from work import *
seeds=[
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
        assert a in src,a
        path=OUT/'fault.lsrk'
        path.write_text(src.replace(a,b,1))
        env=dict(os.environ)
        if os.uname().sysname=='Darwin':env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
        p=subprocess.run([LASER,'test',path,'--json'],env=env,cwd=OUT,capture_output=True,text=True)
        if not p.returncode or '"failed"' not in p.stdout or not json.loads(p.stdout)['failed']:
            raise AssertionError((name,p.stdout[-700:],p.stderr[-700:]))
        result.append(name)
    return result

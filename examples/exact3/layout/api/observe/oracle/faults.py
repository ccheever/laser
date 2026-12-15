from work import *
seeds=[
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

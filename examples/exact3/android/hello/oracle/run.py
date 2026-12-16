libs=libraries('sha2@0.10.9')
compare(libs,['sha2'],filter_lines='cargo::')
if mode!='bench':
    traces=[]
    for i,data in enumerate([b'',b'',b'',b'a',b'\0\0\0',b'\0\0\0\xff',b'\1\0\0\4',b'\0\1\0',b'\0\0\0\4',b'\0\0\0',b'\0\0\0']):
        env['CARGO_CFG_TARGET_OS']='android' if i else 'linux'
        name='bad\nname' if i==9 else 'android.plan'
        if i==1: env.pop('EXACT_ANDROID_PLAN',None)
        else: env['EXACT_ANDROID_PLAN']=name
        if i==10: env.pop('OUT_DIR',None)
        else: env['OUT_DIR']='.'
        (work/name).unlink(missing_ok=True)
        if i!=2: (work/name).write_bytes(data)
        result=[]
        for arm in ['original','adapter']:
            path=work/'links.rs'
            path.unlink(missing_ok=True)
            result.append((run(2,'./compare',arm),path.read_bytes() if path.exists() else None))
        assert result[0]==result[1],result
        traces.append(result[0][0])
    ev['traces']=traces

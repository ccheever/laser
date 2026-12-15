import json, random
def emit(op,value=None,**kw):
    print(json.dumps(dict(op=op,value=value,**kw),separators=(',',':')))
rng=random.Random(1209008)
a,b='1.0.0-rc.1','1.0.0-rc.2'
manifest='{ "name": "shop", "toolchainRelease": "1.0.0-rc.1" }'
sources=[['app.ts','import { x } from "@exact/legacy-http";\n// uses storage.sqlite here\n']]
def update(old,new,text='',files=None):
    emit('update',text,sources=files or [],**{'from':old,'to':new})
update(a,b,manifest,sources)
update(b,a,manifest)
update(b,'1.0.0','{ "toolchainRelease": "1.0.0-rc.2" }')
linked=['core','store.collection']
def row(v,sha,names):
    return dict(binary_version=v,toolchain_release=v,toolchain_sha256=sha,linked_surfaces=names)
rows=[row(a,'a'*64,linked),row(b,'b'*64,linked+['camera.capture'])]
emit('ota',linked,rows=rows)
emit('ota',['core','camera.capture'],rows=rows)
emit('ota',['core'],rows=[row(a,'not-a-sha256',['core'])])
emit('ota',[],rows=[])
parts={'ios-dev-host':dict(sha256='c'*64,archive_bytes=1800000)}
def pin(i,v,status,r,c):
    return dict(sequence=i,signed_at=i*1000,commit=str(i)*40,version=v,status=status,record_sha256=r*64,core_sha256=c*64,core_bytes=41000+1000*i,parts=parts)
pins=[pin(1,a,'active','a','b'),pin(2,b,'withdrawn','d','e')]
for text,allow in [(a,False),('1'*40,False),(b,False),(b,True),('9.9.9',False)]:
    emit('resolve',text,allow=allow,rows=pins)
emit('resolve',a,rows=pins+[pins[1]|dict(version=a),pins[1]|dict(version=a,status='active')])
hosts='x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu aarch64-apple-darwin x86_64-pc-windows-msvc'.split()
targets=hosts+['aarch64-apple-ios','aarch64-apple-ios-sim','aarch64-linux-android','any']
for h in hosts:
    for t in ['web','android','ios','macos','windows']:
        emit('platform',host=h,target=t)
        emit('platform',host=h,target=t,xcode=True,sdk=True,remote=True)
    for release,stamp in [(False,True),(True,True),(False,False)]:
        emit('ios',host=h,release=release,stampable=stamp)
emit('platform',host=hosts[3],target='ios',remote=True)
emit('platform',host=hosts[2],target='ios',xcode=True)
emit('ios',host=hosts[2],release=True,stampable=True,xcode=True)
for p in ['preview','app-store','play','enterprise','app-drop','direct','App Store','appdrop','APPSTORE','bad"\n']:
    emit('profile',p)
for grants in [[],['storage.collection','secret.keep'],['auth.','fs.','storage.x'],['storage'],['fs.a']]:
    emit('privacy',grants)
emit('inventory')
emit('policy')
emit('native')
for t in targets+['bad\t','']:
    emit('target',t)
    emit('artifact',t)
for c in 'core javascript browser web-motion web-bake ios-host ios-dev-host ios-sim-host android-host game-engine managed-rust debug-symbols'.split():
    emit('component',c)
    for t in targets:
        emit('pack',c,target=t)
    emit('accepts',c,target=rng.choice(targets),host=rng.choice(hosts))
emit('component','none')
for target,host in [(hosts[0],hosts[1]),(hosts[0],hosts[0]),('bad','wrong'),('wrong',hosts[0])]:
    emit('accepts','core',target=target,host=host)
emit('refuse','test')
emit('refuse','test',remedy='fix')
for pair in [(None,None),('','sdk'),('first','second')]:
    emit('root',home='/tmp/home',ANDROID_HOME=pair[0],ANDROID_SDK_ROOT=pair[1])
for entries in [[],['android-37'],['android-36','android-38'],['android-36.1','android-36.1.0','android-36.00'],['android-+38','android-00038.0','android-4294967296','android-35','android-37.','no']]:
    for flag in [False,True]:
        emit('jar',[[n,True] for n in entries]+[['android-99',False]],allow=flag)
for ver in ['1.0','1.0.0.3','1.0.0-rc.10','2.0.0','+1.00.0-','4294967295.0.0','4294967296.0.0']:
    update(a,ver,manifest+manifest,[['a','storage.sqlite\r\n@exact/legacy-@exact/legacy-\nstorage.sqlite']])
update('bad','bad')
for i in range(12):
    sha=rng.choice(['x','f','A'])*rng.choice([63,64,65])
    emit('ota',rng.choice([[],linked]),rows=rows+[row('other',sha,[])])
    update(a,f'1.0.{i}',files=[['🌎',rng.choice(['x','storage.sqlite','@exact/legacy-'])*i]])
file=dict(sha256='x',bytes=2**64-1,executable=True)
m=dict(files={'Ω':file,'a':file},parts={},commit='sha',version=1,component='javascript',target='any')
for typ,v in [('File',file),('Manifest',m),('Manifest',m|dict(other='bad')),('File',file|dict(bytes=-1)),('ReleaseReceipt',dict(sequence=1,signed_at=5,head_sha256='a')),('CatalogReleasePin',{k:v for k,v in pins[0].items() if k not in ('version','parts')}),('CohortRefusal',dict(WithdrawnRelease=dict(selector='a',sequence=2))),('Component','bad')]:
    emit('wire',v,type=typ)
for home,first in [([47,255],None),([47,255,47],None),([47,255],[240,140])]:
    emit('root',home=home,ANDROID_HOME=first,ANDROID_SDK_ROOT=None)
emit('jar',[],allow=True)
for t in ['a\0\u0301\u200b','ä🚀','ß\x7f','\x1c',"a'b"]:
    emit('artifact',t)
    emit('profile',t)
for ty,v in [
    ('Part',parts['ios-dev-host']),('CatalogPartPin',parts['ios-dev-host']),
    ('ReleaseHead',dict(sequence=2**64-1,signed_at=0,target='x',commit='y',record_sha256='a',core_sha256='b',signature='z')),
    ('Packed',dict(hash='h',raw_bytes=9,archive_bytes=8,files={'z':[2,4],'a':[0,9]})),
    ('Installed',dict(directory='test',fetched_bytes=2**64-1)),('CohortReceipt',rows[0]),
    ('CohortBuildPlan',dict(binary_version='1',toolchain_release='2',toolchain_sha256='c',bundle_id='d')),
    ('CatalogReleaseStatus','withdrawn'),('HostBuildMode','local-stamp'),('StabilityStatus','experimental'),
    ('ManualStep',dict(file='f',line=42,reason='test')),('CodemodEdit',dict(file='x',description='d',updated_content='')),
    ('UpdatePlan',dict(from_version='1',to_version='2',edits=[],manual_steps=[])),
    ('HostEnvironment',dict(has_xcode=True,has_android_sdk=False,has_remote_ios_host=True,game_module=True)),
    ('DistributionProfile','app-store'),('ReleasePlatform','macos'),('CohortRefusal','NoCohorts')]:
    emit('wire',v,type=ty)
emit('sdk_version')
for name,n in [('tag-at',8),('profile-at',5),('status-at',2)]:
    for i in range(n+1):emit(name,i)
# T2 includes the first non-host tag (numeric id 4).
for h in targets[4:]+['bogus','ios-arm64']:
    emit('platform',host=h,target='web')
    emit('ios',host=h)
update(a,b,manifest,[['\u0085','storage.sqlite\u2028']])
# Adversarial ordering, ordinal boundaries and wire field failures.
emit('resolve',a,rows=[pins[1]|dict(version=a,status='active'),pins[0]])
for old,new in [('1.2.3','2.1.0'),('1.0.0-rc','1.0.0-rc1'),('..0','1.0.0'),('1.0.0','1..1')]:
    update(old,new)
update(a,b,'_'*len('"toolchainRelease": "')+a+'"')
for name in ['BAD TAG','\x80','\xad','a b','\x01\b\f\r\n\t"\\']:
    emit('artifact',name)
emit('refuse','missing',code='other')
for ty,spellings in [
    ('Component','core javascript browser web-motion web-bake ios-host ios-dev-host ios-sim-host android-host game-engine managed-rust debug-symbols'),
    ('CatalogReleaseStatus','active withdrawn'),('DistributionProfile','app-store play enterprise app-drop direct'),
    ('HostBuildMode','local-no-platform-sdk local-android-sdk local-xcode local-stamp remote-prebuilt-ios-host'),
    ('ReleasePlatform','web ios android macos windows'),('StabilityStatus','frozen experimental')]:
    for v in spellings.split()+['invalid']:emit('wire',v,type=ty)
for ty,v in [
    ('File',file|dict(executable=1)),('CatalogReleasePin',pins[0]|dict(commit=False)),
    ('CatalogReleasePin',pins[0]|dict(record_sha256=3)),
    ('UpdatePlan',dict(from_version='1',to_version='2',edits=[],manual_steps={})),
    ('CohortRefusal',dict(ReleaseNotFound=dict(selector='a'))),
    ('CohortRefusal',dict(InvalidToolchainDigest=dict(binary_version='a',digest='x'))),
    ('CohortRefusal',dict(InvalidToolchainDigest=dict(binary_version=0,digest='x'))),
    ('CohortRefusal',dict(UnsupportedLinkedSurface=dict(binary_version='a',surface='x')))]:
    emit('wire',v,type=ty)
for key in ['target','commit']:
    h=dict(sequence=1,signed_at=0,target='x',commit='c',record_sha256='r',core_sha256='c',signature='s')
    emit('wire',h|{key:False},type='ReleaseHead')
update('1.0.0','.0.0')
update('1.0.0','2.1.')
update('1.0.0-rc','1.0.0-rc\x00')
# Nested schema failures must invalidate the complete record.
emit('wire',m|dict(parts={'broken':dict(sha256='x')}),type='Manifest')
emit('wire',h|dict(core_sha256=False),type='ReleaseHead')
emit('wire',pins[0]|dict(status='invalid'),type='CatalogReleasePin')
emit('wire',dict(WithdrawnRelease=dict(selector='a',sequence=-1)),type='CohortRefusal')
emit('wire',dict(ReleaseNotFound=['selector','a']),type='CohortRefusal')
# T3. Keep the target fixed while crossing the host-only tag boundary.
for h in targets[3:5]:
    emit('accepts','browser',target=targets[0],host=h)

"""Build the Apple K units together without running an oracle or test."""
import hashlib, json, os, re, runpy, shutil, subprocess, sys
from pathlib import Path

laser=os.environ['LASER']

def compile_k(folder,source,output,*options):
    output.unlink(missing_ok=True)
    args=[laser,'build',source,'--release','--lean',*options,'--json']
    result=json.loads(subprocess.check_output(args,cwd=folder,text=True))
    if not result['ok'] or result['verification_mode']!='lean4' or not output.stat().st_size:
        raise RuntimeError(f'No verified output for {source}')
    return result

def gestures():
    # The group's standalone build also compiles a Rust facade. Use the
    # group's source builders here and stop after its two K archives.
    folder=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'apple-gestures'/os.environ['K_PIN']
    folder.mkdir(parents=True,exist_ok=True)
    shutil.copyfile('../types.lsrk',folder/'types.lsrk')
    sys.path.insert(0,str(Path('oracle').resolve()))
    audit=runpy.run_path('oracle/audit.py')
    audit['snapshots']()
    code=runpy.run_path('oracle/test.py')['joined']()
    audit['inspect'](code)
    (folder/'gestures.lsrk').write_text(code)
    owner=folder/'libgestures.a'
    compile_k(folder,'gestures.lsrk',owner,'--target=native64',
              '--emit-abi',folder,'--static-lib',owner)
    os.chdir('vendor/motion')
    motion=folder/'motion'
    abi=motion/'abi'
    abi.mkdir(exist_ok=True,parents=True)
    separate=runpy.run_path('oracle/schemas.py')['separate']
    source='\n'.join(Path(p).read_text() for p in Path('join').read_text().splitlines())+'\n'
    body,_=separate(source,motion)
    audit['inspect'](body)
    (motion/'motion.lsrk').write_text(body)
    library=abi/'libmotion.a'
    compile_k(motion,'motion.lsrk',library,'--symbol-prefix','applemotion',
              '--emit-abi',abi,'--static-lib',library)
    Path(os.environ['APPLE_LIBRARIES']).write_text(f'{owner}\n{library}\n')

def group(name):
    # Stage the same production sources as each native owner build. Asking
    # for a Rust owner binding would also invoke rustc on its metadata.
    sys.path.insert(0,str(Path('oracle').resolve()))
    target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
    work=target/('apple-snapshot' if name=='snapshot' else 'apple-unit-'+name)
    work.mkdir(exist_ok=True)
    os.environ['TMPDIR']=str(work)
    libs=[]
    def archive(stem,code,lib=None,prefix=None):
        filename=stem+'.lsrk'
        (work/filename).write_text(code)
        output=work/('lib'+(lib or stem)+'.a')
        args=['--symbol-prefix',prefix] if prefix else []
        compile_k(work,filename,output,*args,'--target=native64','--emit-abi',work/(stem+'abi'),'--static-lib',output)
        libs.append(output)
    if name=='snapshot':
        import program
        program.verify_providers()
        program.stage(work)
        for filename in ('probe.lsrk','branch.lsrk'):
            shutil.copyfile(filename,work/filename)
        # Reuse the group's raw catalogue and scene tier assembly too.
        # Calling its build() would check rustc and generate an owner binding.
        src=runpy.run_path('oracle/check.py')['observed_source']()
        for filename in ('pixel.lsrk','response.lsrk'):
            src+='\n'+Path(filename).read_text()
        archive('shot',src,prefix='appleshot_')
        archive('branches',Path('branches.lsrk').read_text())
    if name=='canvas':
        import assemble, owners
        archive('unit',assemble.stage(),'apple_canvas','applecanvas_')
        archive('worker',owners.owner_source('worker'),'apple_canvas_worker')
    if name=='text':
        subprocess.run([sys.executable,'-B','../oracle/group.py','build'],check=True)
        libs.append(work/'libapple_text.a')
        spec=runpy.run_path('oracle/build.py')
        spec['stage']()
        for label in ('flow','fonts'):archive(label,spec['extra_source'](label))
        archive('tier',spec['tier_source'](),'appletexttier','appletexttier_')
        for label,files in [('bucket',['cache','bucket']),('styled',['styled','callback'])]:
            archive(label,spec['providers']()+''.join(spec['library'](file) for file in files))
    if not libs:raise ValueError(name)
    Path(os.environ['APPLE_LIBRARIES']).write_text(''.join(str(p)+'\n' for p in libs))

def units(libraries):
    # Use the exact compiler inputs of the native build, never another
    # build's inventory of files left in a warm target directory.
    paths={}
    for lib in libraries:
        stem=lib.stem[3:]
        if stem=='motion': source=lib.parent.parent/'motion.lsrk'
        elif stem=='apple_control': source=lib.parent/'entry.lsrk'
        elif stem=='apple_canvas_worker': source=lib.parent/'worker.lsrk'
        elif stem=='appletexttier': source=lib.parent/'tier.lsrk'
        elif stem.startswith('apple_'): source=lib.parent/'unit.lsrk'
        else: source=lib.with_name(stem+'.lsrk')
        if stem in paths or not source.is_file(): raise ValueError(str(lib))
        paths[stem]=source
    # Keep the full base exports from motion and the shared definitions
    # from the gesture owner before their smaller private copies.
    return [paths.pop('motion'),paths.pop('gestures'),paths.pop('appletexttier'),*paths.values()]

# Coalesce only complete matching declarations from the same providers.
# The source can include both a private selection and a public export.
declaration=re.compile(r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum) (\w+)\b[^\n]*(?:\n(?:\n)*\t[^\n]*)*',re.M)
import_line=re.compile(r'^from "([^"]+)" import (.*)$',re.M)

def assemble(root,folder,paths):
    import session_providers
    imports={}
    modules={}
    definitions={}
    copies=0
    exports=set()
    def unique(m):
        nonlocal copies
        name=m[1]
        if m[0].startswith('@export_abi'): exports.add(name)
        text=m[0].removeprefix('@export_abi\n').removeprefix('pub ')
        if name not in definitions:
            definitions[name]=text
            return m[0]
        if definitions[name]!=text:
            raise ValueError('Conflicting K definitions for '+name)
        copies+=1
        return ''
    def publish(base,name):
        path=base/name
        data=path.read_bytes()
        if name in modules:
            if modules[name]!=data: raise ValueError('Conflicting K modules for '+name)
            return
        modules[name]=data
        for nested in import_line.finditer(data.decode()):
            publish(base,nested[1])
    def stage(path):
        def sibling(m):
            name=m[1]
            base=root if path.parent==root/'shared' and name=='types.lsrk' else path.parent
            shared=root/'shared'/name
            if shared.is_file():
                # The native owners embed these definitions. Keep one
                # checked copy and avoid a second namespace for the row.
                if shared.read_bytes()!=(base/name).read_bytes():raise ValueError(name)
                return ''
            publish(base,name)
            imports.setdefault(name,{}).update(dict.fromkeys(m[2].split(', ')))
            return ''
        return declaration.sub(unique,import_line.sub(sibling,path.read_text()))
    parts=[stage(path) for path in paths]
    for path in sorted((root/'shared').glob('*.lsrk')):
        parts.append(stage(path))
    providers={}
    for name,policy in [('observe','persist'),('markdown','markdown')]:
        code,providers[name]=session_providers.module(name,policy)
        parts.append(declaration.sub(unique,code))
    # Provider roots can also be present in the motion archive. Discard
    # an import only after comparing the entire module, including helpers.
    for name,data in modules.items():
        contents={m[1]:m[0].removeprefix('@export_abi\n').removeprefix('pub ')
                  for m in declaration.finditer(data.decode())}
        if contents and all(definitions.get(k)==v for k,v in contents.items()):
            if not set(imports.get(name,{}))<=contents.keys():raise ValueError(name)
            imports.pop(name,None)
        (folder/name).write_bytes(data)
    header=[f'from "{path}" import '+', '.join(names) for path,names in imports.items()]
    # Arena loans are K-internal calls. Wasm exports cannot lend arenas.
    body=re.sub('^pub fn apple_shared_', 'fn apple_shared_', '\n'.join(parts),flags=re.M)
    output=set(re.findall(r'^@export_abi\n(?:pub )?fn (\w+)',body,re.M))
    if output!=exports: raise ValueError('Lost K exports '+str(sorted(exports-output)))
    source=folder/'all.lsrk'
    source.write_text('\n'.join([*header,body]))
    return dict(units=len(paths),provider_files=providers,coalesced=copies,exports=len(output),
                sha256=hashlib.sha256(source.read_bytes()).hexdigest())

def build(root,work,libraries):
    folder=work/'fleet'
    if folder.exists(): shutil.rmtree(folder)
    folder.mkdir()
    report=assemble(root,folder,units(libraries))
    for arch,out,flags in [
        ('native64','libjoined.a',['--static-lib','./libjoined.a','--emit-abi','./abi']),
        ('wasm32','joined.wasm',['-o','joined.wasm'])]:
        result=compile_k(folder,'all.lsrk',folder/out,'--target='+arch,*flags)
        report[arch]=dict(file=out,bytes=(folder/out).stat().st_size,
                          verification=result['verification_mode'],approved=result['lean_approved'],
                          residual=result['lean_total']-result['lean_approved'])
        print('Built',arch,report[arch],flush=True)
    return report

if __name__=='__main__':
    if sys.argv[1:]==['gestures']: gestures()
    else: group(sys.argv[1])

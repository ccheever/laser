"""Replace bodies in a disposable game workspace, preserving docs and test sources."""
import hashlib
import os
from pathlib import Path
import re
import shutil

here = Path(__file__).resolve().parent

def arguments(kind, name, params):
    if name in ('default','day'): return ''
    if name=='new':
        return {'material':'base[0].to_bits(),base[1].to_bits(),base[2].to_bits()',
                'shadows':'','solid':'shape.0,material.0'}.get(kind,
                'direction.x.to_bits(),direction.y.to_bits(),direction.z.to_bits(),illuminance.to_bits()')
    args=['&bridge::'+kind+'('+('&' if kind in ('fill','sun') else '')+'self)']
    for field,ty in re.findall(r'(\w+): (\[f32; \d\]|\w+)',params):
        if ty=='AlphaMode':
            args+=['tag','cutoff']
        elif ty.startswith('['):
            args.extend(f'{field}[{i}].to_bits()' for i in range(int(ty[-2])))
        elif ty=='f32': args.append(field+'.to_bits()')
        else: args.append(field+' as u32')
    return ','.join(args)

def builders(source):
    kinds=['Material','Solid','Sun','Shadows','Default for Shadows','Fill','Environment']
    total=0
    def replace_impl(item):
        nonlocal total
        kind=item[1].split()[-1].lower()
        def replace_body(method):
            nonlocal total
            total+=1
            name,params=method[2],method[3]
            args=arguments(kind,name,params)
            pre=''
            if name=='alpha':
                pre='let (tag,cutoff)=match alpha {AlphaMode::Opaque=>(0,0),AlphaMode::CutOut(x)=>(1,x.to_bits()),AlphaMode::Blended=>(2,0)};'
            return (method[1].replace('mut self','self')+'\n        '+pre+
                    f'bridge::from_{kind}(g3_native::g3_{kind}_{name}({args}).unwrap())\n    }}')
        return re.sub(r'(?ms)^(    (?:pub )?fn (\w+)\((.*?)\) -> \w+ \{).*?^    }',
                      replace_body,item[0])
    source=re.sub(r'(?ms)^impl ('+'|'.join(kinds)+r') \{.*?^}',replace_impl,source)
    assert total==32,total
    for label in ('Override','Fog'):
        pos=source.index('pub struct '+label+' {')
        start=source.rindex('#[derive(',0,pos)
        source=source[:start]+source[start:pos].replace('Default, ','')+source[pos:]
    return (source.replace(', exact_game_core::Data)]', ')]')
            .replace('Debug, Default, PartialEq, Eq)]\npub enum ShadowQuality',
                     'Debug, PartialEq, Eq)]\npub enum ShadowQuality').replace('    #[default]\n',''))

def declaration(rows):
    # The generic Cursor API requires a statically typed field at each slot.
    slots=[]
    told=[]
    fields=[]
    for i,(_,width,name) in enumerate(r for r in rows if r[0]=='field'):
        ty='Option<f32>' if width=='1' else f'Option<[f32;{width}]>'
        slots.append(f'd::Slot{{tag:{i},name:"{name}",shape:<{ty} as Data>::shape,skip:d::skip::<{ty}>,default:None}}')
        told.append(f'd::Told{{unit:"",default:None,about:<{ty} as Data>::about}}')
        fields.append(f'{name}: c.field(r)?')
    (_,key,label),=[r for r in rows if r[0]=='type']
    return f"""
    static SLOTS:&[d::Slot]=&[{','.join(slots)}];
    const DECLARED_ID:u64={key};
    impl d::Named for {label} {{ const NAME:&'static str="{label}"; }}
    impl d::SavedField for {label} {{ const INLINE:bool=true; }}
    static ABOUT:d::About=d::About::Record("{label}",d::Fields{{
        form:d::Form::Named,fields:&[{','.join(told)}],marked:&d::DESCRIBED
    }});
    fn saved(r:&mut Reader,id:u64)->Result<{label},DecodeError>{{
        let mut c=d::Cursor::default();
        c.plan(r,id,SLOTS)?;
        let value={label}{{{','.join(fields)}}};
        c.finish(r);
        Ok(value)
    }}
    """

def registry(entries):
    # Associated constants and the static list use K's ordered ID table.
    # The runtime call verifies the actual static against the linked module.
    ids=[key for kind,key,_ in entries if kind=='look']
    label,*names=[name for kind,_,name in entries if kind=='look']
    rows=[]
    code=['mod bridge; mod values_data;','use exact_game_core::{Class,Component,Listed,ListId,List,Look,LookEntry};',
          f'const LIST_ID: ListId=ListId({ids[0]});']
    for i,ty in enumerate(names):
        code.append(f'''impl Component for {ty} {{
            const ID:u64={ids[i+1]};
            const LIST:ListId=LIST_ID;
            const INDEX:u32={i};
            const CLASS:Class=Class::Look;
            const LISTED:Listed=Listed::by_the_list_macro();
        }}
        impl Look for {ty} {{}}''')
        rows.append(f'LookEntry{{id:<{ty} as Component>::ID,name:exact_game_core::data::shown("{ty}")}}')
    code.append('''pub fn list() -> &'static List {
        static LIST: List=List {
            id:LIST_ID, name:exact_game_core::data::shown("G3_LIST_NAME"),
            #[cfg(not(all(target_arch="wasm32",not(debug_assertions))))]
            path:module_path!(),columns:&[],looks:&['''+','.join(rows)+'''],
            resources:&[],cues:&[],deadlines:None,
        };
        assert_eq!(g3_native::g3_list(0).unwrap(),LIST.id.0);
        for (i,row) in LIST.looks.iter().enumerate() {
            assert_eq!(g3_native::g3_list(i as u32+1).unwrap(),row.id);
        }
        &LIST
    }''')
    return '\n'.join(code).replace('G3_LIST_NAME',label)+'\n'

def witnessed(binding):
    # Trace *after* the generated wrapper has checked the ABI status.
    helper=(here.parents[1]/'sun/oracle/adapter/witness.rs').read_text()
    def insert(m):
        return m[0]+f'\n    crate::g3_witness("{m[1]}");'
    result=re.sub(r'(?ms)^pub fn (g3_\w+)\((?:(?!\n\}).)*?LaserError::from_status\(st\)\?;',insert,binding)+helper
    assert result.count('crate::g3_witness(')==len(re.findall(r'(?m)^pub fn g3_',binding))>0
    return result

def witnesses(debug,trace):
    ok=set(re.findall(r'(?m)^test ((?:cascades|cover|seams|shadow|shadow_quality)::\w+)(?: - should panic)? \.\.\. ok$',debug))
    hits={}
    for line in trace.read_text().splitlines():
        test,entry=line.split('\t')
        hits.setdefault(test,set()).add(entry)
    assert ok and ok==hits.keys(),(ok-hits.keys(),hits.keys()-ok)
    return {key:sorted(hits[key]) for key in sorted(ok)}

def prepare(run,work,tree):
    dest=work/'overlay'
    dest.mkdir()
    for file in ['package.json','rust-toolchain.toml']:
        shutil.copy(tree/file,dest)
    for sub in ['game','gpu','apple/world','android/shell']:
        shutil.copytree(tree/sub,dest/sub,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
    game=dest/'game'
    src=game/'3d/src'
    binding=work/'abi/g3.rs'
    # A separate dependency keeps generated unsafe FFI out of forbid(unsafe_code).
    bind=dest/'g3-native'
    bind.mkdir()
    import seams
    (bind/'lib.rs').write_text(seams.instrument(witnessed(binding.read_text())))
    shutil.copy(work/'libg3.a',bind)
    (bind/'Cargo.toml').write_text('''[package]
name = "g3-native"
version = "0.0.0"
edition = "2021"
[lib]
path = "lib.rs"
''')
    (bind/'build.rs').write_text('''fn main() {
        println!("cargo:rustc-link-search=native={}",env!("CARGO_MANIFEST_DIR"));
        println!("cargo:rustc-link-lib=static=g3");
        println!("cargo:rerun-if-changed=libg3.a");
    }''')
    toml=game/'3d/Cargo.toml'
    toml.write_text(toml.read_text().replace('[dependencies]\n','[dependencies]\ng3-native = { path = "../../g3-native" }\n'))
    lock=game/'Cargo.lock'
    data=lock.read_text()
    pos=data.index('dependencies = [\n',data.index('name = "exact-game-3d"\n'))+len('dependencies = [\n')
    lock.write_text(data[:pos]+' "g3-native",\n'+data[pos:]+'\n[[package]]\nname = "g3-native"\nversion = "0.0.0"\n')
    run('rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','g3_native',
        binding,'-Lnative=.','-lstatic=g3','-o','libg3_native.rlib')
    fixture=re.search(r'const SOURCE: &str = .*?;', (src/'text/tests.rs').read_text())[0]
    (work/'source.rs').write_text(fixture)
    shutil.copy(here/'constants.rs',work)
    run('rustc','--edition=2021','-O','--extern','k=libg3_native.rlib','constants.rs','-o','constants')
    entries=[s.split() for s in run('./constants').splitlines()]
    (src/'declaration.rs').write_text(declaration(entries))
    shutil.copy(here/'data.rs',src/'values_data.rs')
    lib=src/'lib.rs'
    source=builders(lib.read_text().split('components! {')[0])
    lib.write_text(source.replace('use exact_game_core::components;','')+registry(entries))
    for file in ['bridge.rs','finishes.rs','encode.rs','text.rs']:
        shutil.copy(here/file,src)
    addition=here.parents[1]/'sun/oracle/adapter'
    run('rustc','--edition=2021','-O','--extern','k=libg3_native.rlib',addition/'constants.rs','-o','sun_constants')
    run('./sun_constants')
    for name in ('cascade.rs','shadow_quality.rs'):
        shutil.copy(addition/name,src)
    from clusters.oracle.adapter.overlay import install,admission
    local=install(src)
    lamp_list=registry([('look',key,name) for kind,key,name in entries if kind=='lamp'])
    admission(src,lamp_list.replace('mod bridge; mod values_data;','').replace('g3_native::g3_list(', 'g3_native::g3_lamp_list('))
    local.append('lamps.rs')
    from atlas.oracle.adapter.overlay import install as atlas_install
    local.extend(atlas_install(src,registry,entries))
    from sky.oracle.adapter.overlay import install as sky_install
    local.extend(sky_install(src,registry,entries,work))
    from effects.oracle.adapter.overlay import install as effects_install
    local.extend(effects_install(src,registry,entries))
    from geometry.oracle.adapter.overlay import install as geometry_install
    local.extend(geometry_install(src,entries))
    from visibility.oracle.adapter.overlay import install as visibility_install
    local.extend(visibility_install(src))
    from models.oracle.adapter.overlay import install as models_install
    local.extend(models_install(src))
    from maps.oracle.adapter.overlay import install as maps_install
    local.extend(maps_install(src))
    from animation.oracle.adapter.overlay import install as animation_install
    local.extend(animation_install(src,registry,entries))
    from sockets.oracle.adapter.overlay import install as sockets_install
    local.extend(sockets_install(src,registry,entries))
    from producer.oracle.adapter.overlay import install as producer_install
    local.extend(producer_install(src))
    for sub in ['3d/tests','3d/examples','sky/tests','terrain/tests','foliage/tests','3d/src/text']:
        for p in (tree/'game'/sub).rglob('*'):
            if p.is_file(): assert p.read_bytes()==(dest/p.relative_to(tree)).read_bytes()
    for p in (tree/'game/3d/src').rglob('*.rs'):
        if p.relative_to(tree/'game/3d/src').as_posix() not in ['lib.rs','finishes.rs','encode.rs','text.rs','cascade.rs','shadow_quality.rs',*local]:
            assert p.read_bytes()==(dest/p.relative_to(tree)).read_bytes()
    shutil.copy(tree/'game/3d/src/text.rs',work)
    shutil.copy(here.parent/'shaders.rs',work)
    run('rustc','--edition=2021','-O','--extern','k=libg3_native.rlib','shaders.rs','-o','shaders')
    shaders,cases=map(int,run('./shaders',tree/'game/3d/src').split())
    assert shaders==len(list((tree/'game/3d/src').glob('*.wgsl'))) and cases==shaders*6
    return game,dict(shaders=shaders,capacities=cases)

def integrate(run,work,tree):
    game,shader_check=prepare(run,work,tree)
    print('Testing unmodified 3D and sky against the K library',flush=True)
    os.environ['G3_FIT_TRACE']=str(work/'sun-trace.bin')
    output=run('cargo','test','--offline','--locked','--release','--no-fail-fast',
        '-p','exact-game-3d','-p','exact-game-sky','--','--test-threads=2',cwd=game,merged=True)
    # shadow_quality.rs is compiled only with debug assertions. Exercise
    # every sun module in development as well as the full release workspace.
    trace=work/'test-entries.tsv'
    os.environ['G3_TEST_TRACE']=str(trace)
    debug=run('cargo','test','--offline','--locked','-p','exact-game-3d','--test','suite','--',
        'cascades::','cover::','seams::','shadow::','shadow_quality::','--test-threads=2',
        cwd=game,merged=True)
    del os.environ['G3_TEST_TRACE'],os.environ['G3_FIT_TRACE']
    entries=witnesses(debug,trace)
    from clusters.oracle.adapter.overlay import scenes,extras
    cluster_tests=scenes(run,work,game)
    cluster_tests["extra"]=extras(run,work,game)
    from effects.oracle.adapter.overlay import scenes as glow
    glow_entries=glow(run,work,game)
    from effects.oracle.adapter.overlay import surface_scenes
    surface_entries=surface_scenes(run,work,game)
    from geometry.oracle.adapter.overlay import scenes as geometry_scenes
    geometry_entries=geometry_scenes(run,work,game)
    from visibility.oracle.adapter.overlay import scenes as visibility_scenes
    visibility_entries=visibility_scenes(run,work,game)
    from models.oracle.adapter.overlay import scenes as models_scenes
    models_entries=models_scenes(run,work,game)
    from animation.oracle.adapter.overlay import scenes as animation_scenes
    animation_entries=animation_scenes(run,work,game)
    from animation.oracle.adapter.overlay import extras as animation_extras
    animation_extra=animation_extras(run,work,game)
    from sockets.oracle.adapter.overlay import scenes as socket_scenes
    socket_entries=socket_scenes(run,work,game)
    from sockets.oracle.adapter.overlay import extras as socket_extras
    socket_extra=socket_extras(run,work,game)
    from producer.oracle.adapter.overlay import scenes as producer_scenes
    producer_entries=producer_scenes(run,work,game)
    from atlas.oracle.adapter.overlay import scenes as atlas_scenes
    atlas_entries=atlas_scenes(run,work,game)
    from sky.oracle.adapter.overlay import scenes as sky_scenes
    sky_entries=sky_scenes(run,work,game)
    from maps.oracle.adapter.overlay import scenes as maps_scenes, extras as maps_extras
    maps_entries=maps_scenes(run,work,game)
    maps_extra=maps_extras(run,work,game)
    from models.oracle.adapter.overlay import extras as model_extras
    model_extra=model_extras(run,work,game)
    assert all(surface_entries.values())
    assert {'g3_shape_cone','g3_shape_ring','g3_shape_torus'}<=set(surface_entries[
        'effects_and_particles::cone_ring_torus_have_unit_normals_and_valid_indices'])
    counts={}
    for line in output.splitlines():
        if 'Running ' in line or 'Doc-tests ' in line:
            m=re.search(r'exact[-_]game[-_](3d|sky)',line)
            if m: owner='exact-game-'+m[1]
        match=re.match(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored',line)
        if match:
            count=counts.setdefault(owner,dict(passed=0,ignored=0,programs=0))
            count['passed']+=int(match[1])
            count['ignored']+=int(match[2])
            count['programs']+=1
    assert set(counts)=={'exact-game-3d','exact-game-sky'}
    assert all(item['passed']>0 for item in counts.values())
    light_tests=re.findall(r'(?m)^test lamps::tests::(?:point_sample|spot_).*? \.\.\. ok$',output)
    assert light_tests and 'illuminance::Spot::illuminance' in output
    sun_tests=re.findall(r'(?m)^test (?:cascades|cover|seams|shadow|shadow_quality)::.*? \.\.\. ok$',output)
    debug_sun=re.findall(r'(?m)^test (cascades|cover|seams|shadow|shadow_quality)::.*? \.\.\. ok$',debug)
    assert sun_tests and 'shadow_quality_standard_default_p9_and_room_invariant ... ok' in debug
    assert set(debug_sun)=={'cascades','cover','seams','shadow','shadow_quality'}
    assert not re.search(r'(?m)^test (?:cascades|cover|seams|shadow|shadow_quality)::.*? \.\.\. ignored',debug)
    results=re.findall(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored',output)
    assert results and 'finishes_preserve_the_surface_pattern_and_inherited_light ... ok' in output
    assert 'seeded_crlf_keeps_the_same_shader_bytes ... ok' in output
    assert 'sky_and_vortex_validate_coexist_with_bloom_and_occlude_foreground ... ok' in output
    # Both optional world producers import the public receiver generator.
    dependents={}
    for name in ('terrain','foliage'):
        receiver=work/(name+'-receivers.txt')
        os.environ['G3_RECEIVER_TRACE']=str(receiver)
        log=run('cargo','test','--offline','--locked','--release','--no-fail-fast',
            '-p','exact-game-'+name,'--','--test-threads=2',cwd=game,merged=True)
        del os.environ['G3_RECEIVER_TRACE']
        rows=re.findall(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored',log)
        assert rows and any(int(n)>0 for n,_ in rows)
        tests=sorted(set(receiver.read_text().splitlines()))
        assert tests and any('test '+t+' ... ok' in log for t in tests),name
        dependents[name]=dict(programs=len(rows),passed=sum(int(n) for n,_ in rows),
                               ignored=sum(int(n) for _,n in rows),receiver_tests=tests)
    # Re-run the very same wire harness against the integrated public API.
    # Use a separate example only after the unchanged package tests finish.
    shutil.copy(here.parent/'wire.rs',game/'3d/examples/g3_values_wire.rs')
    run('cargo','run','--offline','--locked','--release','-p','exact-game-3d',
        '--example','g3_values_wire',cwd=game)
    for name in ['wire','metadata']:
        assert (game/(name+'.bin')).read_bytes()==bytes.fromhex((here.parent/(name+'.hex')).read_text())
    from clusters.oracle.adapter.overlay import page,recordings
    cluster_tests["recordings"]=recordings(run,work,game)
    cluster_tests['example']=page(run,work,game)
    import seams
    from .consumers import audit
    consumers=audit(work)
    shared=seams.exercise(run,game)
    return dict(profile='release',consumers=consumers,shared_refusals=shared,packages=counts,receiver_dependents=dependents,shader_check=shader_check,
                illuminance_tests=light_tests,clusters=cluster_tests,glow_entries=glow_entries,surface_entries=surface_entries,geometry_entries=geometry_entries,visibility_entries=visibility_entries,models_entries=models_entries,models_extra=model_extra,animation_entries=animation_entries,animation_extra=animation_extra,socket_entries=socket_entries,socket_extra=socket_extra,maps_entries=maps_entries,maps_extra=maps_extra,sky_entries=sky_entries,atlas_entries=atlas_entries,producer_entries=producer_entries,sun_tests=len(sun_tests),sun_entries=entries,
                sun_development={key:debug_sun.count(key) for key in sorted(set(debug_sun))},
                wire_cases=(game/'wire.bin').stat().st_size//192,
                passed=sum(int(a) for a,b in results), ignored=sum(int(b) for a,b in results),
                programs=len(results), archive_sha256=hashlib.sha256((work/'libg3.a').read_bytes()).hexdigest())

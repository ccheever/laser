"""Run in the crate directory. All transient files live below CARGO_TARGET_DIR."""
import collections
import gzip
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys

env = os.environ
laser = env["LASER"]
d = Path(env["S"])
target = Path(env["CARGO_TARGET_DIR"])
mode = sys.argv[1]
commands = []


def run(*args, cwd=None):
    command = list(map(str, args))
    commands.append(" ".join(command).replace(str(d), "$S").replace(laser, "laser").replace(str(target), "$CARGO_TARGET_DIR"))
    print(commands[-1][:160], flush=True)
    result = subprocess.run(command,cwd=cwd,text=True,stdout=subprocess.PIPE)
    if result.returncode:
        if not any("bad_" in arg or arg=="--json" for arg in command):
            print(result.stdout)
        raise subprocess.CalledProcessError(result.returncode,command,output=result.stdout)
    return result.stdout


def laser_test(path, *, negative=False):
    # Invalidated native runs and rejected entries are infrastructure
    # failures. A negative control needs an actual failed assertion.
    exit_code=0
    try:
        raw=run(laser,"test",path,"--json","--native-timeout-ms","3600000")
    except subprocess.CalledProcessError as error:
        raw=error.output
        exit_code=error.returncode
    path.with_suffix(".test.json").write_text(raw)
    result=json.loads(raw)
    assert result["test_report_version"]==2 and not result["entry_errors"], raw[:1500]
    assert result["fuel_exhausted"]==0 and set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    entry,=result["entries"]
    assert Path(entry["path"]).resolve()==path.resolve() and entry["status"]=="complete", raw[:1500]
    statuses={item["name"]:item["status"] for item in entry["tests"]}
    wanted=set(re.findall(r"(?m)^(?:pub )?fn (test_\w+)\(",path.read_text()))
    assert wanted and set(statuses)==wanted and len(entry["tests"])==len(wanted)
    assert all(v in {"failed","passed"} for v in statuses.values()), raw[:1500]
    failed={k for k,v in statuses.items() if v=="failed"}
    assert result["passed"]==len(wanted)-len(failed) and result["failed"]==len(failed)
    assert exit_code==int(bool(failed)) and result["ok"]==bool(not failed)
    if failed:
        print(result["failures"][:5],flush=True)
    print(f'{result["passed"]}/{len(wanted)} passed',flush=True)
    assert negative or not failed
    return failed


def literal(data):
    return 'b"' + ''.join(f'\\x{x:02x}' for x in data) + '"'


def replay(line):
    kind, *args = line.split(' ')
    if kind == 'adler':
        answer, data = args
        return f'return ab_adler32({literal(bytes.fromhex(data))})=={answer}'
    if kind == 'wav':
        rate, channels, data, answer = args
        return f'return ab_wav_case(src: {literal(bytes.fromhex(data))}, rate: {rate}, channels: {channels}, expected: {literal(bytes.fromhex(answer))})'
    if kind in ("solid", "block", "unblock", "image"):
        tag = ["solid","block","unblock","image"].index(kind)+1
        w, h, data, answer = args if tag==4 else [0,0,*args]
        return f'return ab_astc_case(kind: {tag}, w: {w}, h: {h}, src: {literal(bytes.fromhex(data))}, expected: {literal(bytes.fromhex(answer))})'
    if kind=="zlib":
        size, ok, data, answer=args
        return f'return ab_zlib_case(src: {literal(bytes.fromhex(data))}, n: {size}, success: {str(ok=="1").lower()}, expected: {literal(bytes.fromhex(answer))})'
    if kind in ("png","header"):
        seed,w,h,data,answer=args
        return f'return ab_png_case(src: {literal(bytes.fromhex(data))}, seed: {seed}, w: {w}, h: {h}, expected: {literal(bytes.fromhex(answer))}, header: {str(kind=="header").lower()})'
    def raw(arg):
        return literal(bytes.fromhex(arg))
    if kind=="near":
        index,word,names,offsets=args
        return f'return ab_near_case(word: {raw(word)}, names: {raw(names)}, offsets: {raw(offsets)}, want: {index})'
    if kind=="place":
        share,items,coords,used=args
        return f'return ab_place_case(data: {raw(items)}, coords: {raw(coords)}, counts: {raw(used)}, share: {share})'
    if kind=="resolved":
        return f'return ab_resolved_case(tags: {raw(args[0])}, expected: {raw(args[1])})'
    if kind=="facts":
        return f'return ab_facts_case(src: {raw(args[0])}, expected: {raw(args[1])})'
    if kind in ("json","uri","glb"):
        code,src,words,text,data=args
        return f'return ab_document_case(src:{raw(src)}, json:{str(kind=="json").lower()}, code:{code}, words:{raw(words)}, text:{raw(text)}, bytes:{raw(data)})'
    if kind in ("settings","manifest"):
        src,words,strings=args
        return f'return ab_config_case(src:{raw(src)}, words:{raw(words)}, strings:{raw(strings)}, manifest:{str(kind=="manifest").lower()})'
    if kind=="access":
        return f'return ab_access_case(src:{raw(args[0])}, bin:{raw(args[1])}, expected:{raw(args[2])})'
    if kind=="budget":
        nodes,base,limit,used,family,code,src,label=args
        return f'return ab_budget_case(src:{raw(src)}, nodes:{nodes}, base:{base}, limit:{limit}, used:{used}, family:{family}, code:{code}, location:{raw(label)})'
    if kind=="z1digest":
        return f'return ab_astc_z1_digest()=={args[0]}'
    if kind=="texturefault":
        return f'return ab_texturefault_case(code:{args[0]}, found:{args[1]}, enc:{args[2]}, reason:{raw(args[3])}, message:{raw(args[4])}, fix:{raw(args[5])})'
    if kind=="ktx":
        srgb,code,enc,src,answer=args
        return f'return ab_ktx_case(src:{raw(src)}, srgb:{srgb}, code:{code}, enc:{enc}, expected:{raw(answer)})'
    if kind=="transcode":
        return f'return ab_transcode_case(src:{raw(args[1])}, want:{args[0]})'
    if kind=="pack":
        enc,w,h,px,answer=args
        return f'return ab_pack_case(px:{raw(px)}, enc:{enc}, w:{w}, h:{h}, expected:{raw(answer)})'
    if kind=="bind":
        return f'return ab_bind_case(why:{raw(args[5])}, src:{raw(args[0])}, names:{raw(args[1])}, offsets:{raw(args[2])}, code:{args[3]}, expected:{raw(args[4])})'
    if kind=="dispatch":
        return f'return ab_dispatch_case(variants:{args[0]}, hashed:{args[1]}, decoded:{args[2]}, made:{args[3]})'
    if kind=="variants":
        return f'return ab_variants_case(name:{raw(args[0])}, records:{raw(args[1])}, joint:{raw(args[2])}, trailer:{raw(args[3])})'
    if kind=="publish":
        fields=["src","names","desc","req","catalogue","paths","facts","ledger"]
        return f'return ab_publish_case(mode:{args[0]}, '+', '.join(f'{name}:{raw(value)}' for name,value in zip(fields,args[1:]))+')'
    if kind=="layers":
        return f'return ab_layers_case(why:{raw(args[7])}, code:{args[0]}, index:{args[1]}, mask:{args[2]}, x:{raw(args[3])}, y:{raw(args[4])}, xs:{raw(args[5])}, ys:{raw(args[6])})'
    if kind=="collision":
        return f'return ab_collision_case(ignore:{args[0]}, unchecked:{args[1]}, count:{args[2]}, text:{raw(args[3])}, rows:{raw(args[4])})'
    if kind=="facterror":
        return f'return ab_fact_error_case(code:{args[0]}, bits:{args[1]}, src:{raw(args[2])}, why:{raw(args[3])}, fix:{raw(args[4])})'
    if kind=="factcheck":
        return f'return ab_fact_for(kind:{args[0]}, code:{args[1]}, name:{raw(args[3])})=={args[2]} and ab_fact_bits(mask:8, code:{args[1]}, name:{raw(args[3])})=={args[4]}'
    if kind=="admit":
        return f'return ab_admit_case(want:{args[0]}, have:{args[1]}, whole:{args[2]}, named:{args[3]}, code:{args[4]}, path:{raw(args[5])}, key:{raw(args[6])})'
    if kind=="importaction":
        return f'return ab_import_action(kind:{args[0]}, flags:{args[1]}, group:{raw(args[3])})=={args[2]}'
    if kind=="bakeissue":
        fields="code flags line first second id where_line name arg file why hint".split()
        assert len(fields)==len(args)
        call=", ".join(key+":"+(args[i] if i<7 else raw(args[i])) for i,key in enumerate(fields))
        return "return ab_bake_issue_case("+call+")"
    if kind=="nameerror":
        return f'return ab_name_error_case(code:{args[0]}, want:{args[1]}, have:{args[2]}, id:{args[3]}, name:{raw(args[4])}, arg:{raw(args[5])}, why:{raw(args[6])}, fix:{raw(args[7])})'
    if kind=="namecheck":
        return f'return ab_name_for(want:{args[0]}, have:{args[1]}, whole:{args[2]}, skip_missing:false, skip_kind:false, skip_whole:false)=={args[3]}'
    if kind=="rectcheck":
        return f'return ab_rectcheck_case(status:{args[0]}, path:{raw(args[1])})'
    if kind=="transaction":
        return f'return ab_transaction_case(hashed:{args[0]}, decoded:{args[1]}, made_count:{args[2]}, names:{raw(args[3])}, desc:{raw(args[4])}, records:{raw(args[5])}, seen:{raw(args[6])}, expected:{raw(args[7])})'
    if kind=="timeline":
        return f'return ab_timeline_case(count:{args[0]}, names:{raw(args[1])}, ranges:{raw(args[2])}, expected:{raw(args[3])})'
    if kind=="getter":
        return f'return ab_getter_case(src:{raw(args[0])}, key:{raw(args[1])}, expected:{raw(args[2])}, string:{raw(args[3])})'
    if kind=="simulation":
        return f'return ab_simulation_case(count:{args[0]}, names:{raw(args[1])}, raw:{raw(args[2])}, expected:{raw(args[3])})'
    if kind=="binding":
        return f'return ab_mesh_case(code:{args[0]}, src:{raw(args[1])}, record_bytes:{raw(args[2])})'
    if kind=="channel":
        return f'return ab_channel_case(track:{args[0]}, accepted:{args[1]}, raw:{raw(args[2])})'
    if kind=="shape":
        return f'return ab_shape_case(kind:{args[0]}, sampling:{args[1]}, layer:{args[2]}, cols:{args[3]}, rows:{args[4]}, grid:{args[5]}, whole:{raw(args[6])}, names:{raw(args[7])}, packed:{raw(args[8])}, expected:{raw(args[9])})'
    if kind=="bundle":
        return f'return ab_bundle_case(cat:{args[0]}, code:{args[1]}, src:{raw(args[2])}, desc:{raw(args[3])}, expected:{raw(args[4])})'
    if kind=="modeldigest":
        arm,expected,verdicts,record=args
        return f'return ab_example_case(arm:{arm}, expected:{expected}, verdicts:{raw(verdicts)}, src:{raw(record)})'
    if kind=="outputs":
        return f'return ab_outputs_case(expected:{args[0]}, data:{raw(args[1])}, ends:{raw(args[2])})'
    if kind=="rig":
        return f'return ab_rig_case(code:{args[0]}, src:{raw(args[1])}, expected:{raw(args[2])})'
    if kind=="pose":
        return f'return ab_pose_case(code:{args[0]}, src:{raw(args[1])}, expected:{raw(args[2])})'
    if kind=="palette":
        return f'return ab_palette_case(code:{args[0]}, src:{raw(args[1])}, bin:{raw(args[2])}, expected:{raw(args[3])})'
    if kind=="curves":
        return f'return ab_curve_case(track:{args[0]}, mode:{args[1]}, code:{args[2]}, src:{raw(args[3])}, bin:{raw(args[4])}, expected:{raw(args[5])})'
    if kind=="refusal":
        line,present,file,id,msg,near,fix,expected=args
        return f'return ab_refusal_case(file:{raw(file)}, line:{line}, id:{raw(id)}, message:{raw(msg)}, nearest:{raw(near)}, fix:{raw(fix)}, present:{present}, expected:{raw(expected)})'
    if kind=="geometry":
        return f'return ab_geometry_case(src:{raw(args[1])}, code:{args[0]}, expected:{raw(args[2])})'
    if kind=="motion":
        return f'return ab_motion_case(src:{raw(args[1])}, code:{args[0]}, expected:{raw(args[2])})'
    if kind=="keytime":
        hz,cubic,code,index,src,bin,expected=args
        return f'return ab_times_case(src:{raw(src)}, bin:{raw(bin)}, expected:{raw(expected)}, hz:{hz}, code:{code}, index:{index}, cubic:{cubic})'
    if kind=="tree":
        return f'return ab_tree_case(src:{raw(args[2])}, animated:{args[0]}, code:{args[1]}, expected:{raw(args[3])})'
    if kind=="material":
        return f'return ab_material_case(src:{raw(args[1])}, code:{args[0]}, data:{raw(args[2])}, expected:{raw(args[3])})'
    if kind=="memo":
        tag,hz,packed,key,digest,path,shape,src,record=args
        return f'return ab_memo_case(path:{raw(path)}, shape:{raw(shape)}, src:{raw(src)}, record_bytes:{raw(record)}, kind:{tag}, hz:{hz}, packed:{packed}, key:{key}, digest:{digest})'
    if kind=="texturekey":
        return f'return ab_texture_key(src:{raw(args[3])}, encoding:{args[0]}, srgb:{args[1]})=={args[2]}'
    if kind=="sprite":
        return f'return ab_sprite_case(src:{raw(args[1])}, code:{args[0]}, data:{raw(args[2])}, names:{raw(args[3])})'
    if kind=="tagerror":
        return f'return ab_tagerror_case(code:{args[0]}, frame:{raw(args[1])}, state:{raw(args[2])}, expected:{raw(args[3])})'
    if kind=="tagclip":
        return f'return ab_tagclip_case(dir:{args[0]}, last:{args[1]}, hz:{args[2]}, hit:{raw(args[3])}, lift:{raw(args[4])}, expected:{raw(args[5])})'
    if kind=="ticks":
        return f'return ab_ticks_case(dir:{args[0]}, last:{args[1]}, hz:{args[2]}, expected:{raw(args[3])})'
    if kind=="walk":
        return f'return ab_walk_case(src:{raw(args[1])}, expected:{raw(args[2])}, injected:{args[0]})'
    if kind=="places4":
        return f'return ab_places_case(bits:{args[0]}, expected:{raw(args[1])})'
    if kind=="fittext":
        return f'return ab_fittext_case(index:{args[0]}, src:{raw(args[1])}, expected:{raw(args[2])}, fix:{raw(args[3])})'
    if kind=="modelstats":
        return f'return ab_modelstats_case(src:{raw(args[1])}, expected:{raw(args[2])}, mask:{args[0]})'
    if kind=="normalize":
        return f'return ab_normalize_case(src:{raw(args[2])}, expected:{raw(args[3])}, bits:{args[0]}, code:{args[1]})'
    if kind=="animation":
        return f'return ab_animation_case(code:{args[0]}, wire:{raw(args[4])}, src:{raw(args[1])}, bin:{raw(args[2])}, expected:{raw(args[3])})'
    if kind=="sources":
        keys=("names","spans","flags","first","last","imports","queue","marked","lengths","notes")
        return 'return ab_sources_case('+', '.join(f'{k}:{raw(v)}' for k,v in zip(keys,args))+')'
    if kind=="makepcm":
        return f'return ab_makepcm_case(packed:{args[0]}, src:{raw(args[1])}, expected:{raw(args[2])})'
    if kind=="makesheet":
        return f'return ab_makesheet_case(code:{args[0]}, header:{raw(args[1])}, names:{raw(args[2])}, rects:{raw(args[3])}, src:{raw(args[4])}, expected:{raw(args[5])})'
    if kind=="bundlefault":
        return f'return ab_bundle_text_case(stage:{args[0]}, code:{args[1]}, digest:{args[4] if len(args)>4 else 0}, why:{raw(args[2])}, fix:{raw(args[3])})'
    if kind=="layoutfault":
        return f'return ab_layout_case(header:{raw(args[0])}, names:{raw(args[1])}, rects:{raw(args[2])}, why:{raw(args[3])}, fix:{raw(args[4])})'
    if kind=="sheet":
        return 'return ab_sheet_case('+', '.join(f'{key}:{raw(v)}' for key,v in zip(('header','names','rects','src','result','pixels'),args))+')'
    if kind=="directory":
        return f'return ab_directory_case(publish:{args[0]}, failure:{args[1]}, written:{args[2]})'
    if kind=="ioissue":
        return f'return ab_ioissue_case(code:{args[0]}, path:{raw(args[1])}, expected:{raw(args[2])})'
    if kind=="disk":
        scenario,seed,trace,obs=args
        return f'return ab_disk_case(scenario:{scenario}, seed:{seed}, trace:{raw(trace)}, obs:{raw(obs)})'
    if kind=="resample":
        w,h,size,srgb,src,expected=args
        return f'return ab_resample_case(src:{raw(src)}, expected:{raw(expected)}, w:{w}, h:{h}, size:{size}, srgb:{srgb})'
    raise ValueError(kind)


def emit(rows):
    cases = {}
    for i, line in enumerate(rows):
        name = f"test_ab_{line.split()[0]}_{i}"
        cases[name] = f'@export_abi\npub fn {name}() -> bool:\n\t{replay(line)}\n'
    return cases


def rust(name):
    root = Path(env["RUST_TREE"]) / "game/asset-bake"
    profile = "release" if name == "bench" else "debug"
    flags = ["--release"] if profile == "release" else []
    run("cargo", "build", "--locked", "--offline", "-p", "exact-game-asset-bake", "-p", "exact-game-asset", "-p", "exact-game-core", "-p", "exact-game-clips", "-p", "exact-game-clips-indexed", *flags, cwd=root)
    lib = target / profile
    shutil.copy(root / "tests/common/encode.rs", d)
    shutil.copy(root / "tests/common/game.rs", d)
    shutil.copy("oracle/examples.rs", d)
    shutil.copy("oracle/animation.rs",d)
    for part in ["gltf_animation","gltf_animation_budget"]:
        shutil.copy(root/f"src/{part}.rs",d)
    bake=(root/"src/bake.rs").read_text()
    (d/"sources.rs").write_text(Path("oracle/sources.rs").read_text()+bake[bake.index("fn kind_of("):bake.index("fn kind_name(")])
    loan=Path("oracle/adapter/simulation.rs").read_text().split("pub(crate) fn simulation(")[0]
    (d/"simulation.rs").write_text(loan+Path("oracle/simulation.rs").read_text())
    shutil.copy("oracle/publish.rs", d)
    names=(root/"tests/names.rs").read_text()
    (d/"admission.rs").write_text("use crate as common;\n"+names[names.index("use common::encode"):names.index("#[test]")]+Path("oracle/admission.rs").read_text())
    shutil.copy(root/'tests/models/skin.rs',d)
    shutil.copy(root/'tests/models/arm.gltf',d)
    shutil.copy("oracle/bake.rs", d)
    shutil.copy("oracle/zlib.rs",d)
    shutil.copy("oracle/disk.rs",d)
    shutil.copy("oracle/sheet.rs",d)
    shutil.copy("oracle/model_facts.rs",d)
    shutil.copy(root/'tests/models/mod.rs',d/'models.rs')
    shutil.copy(root.parent/'clips/tests/fixtures/indexed.hex',d)
    for part in ["gltf_json","gltf_document","gltf_accessor"]:
        shutil.copy(root/f"src/{part}.rs",d)
    shutil.copy("oracle/document.rs",d)
    # Capture the private methods verbatim and add only a counter observer.
    def read(mod):
        return (root/"src"/(mod+".rs")).read_text()
    def section(mod,start,end):
        data=read(mod)
        a=data.index(start)
        return data[a:data.index(end,a)]
    (d/"pose.rs").write_text(Path("oracle/pose.rs").read_text()+"fn rest("+read("gltf_motion").split("fn rest(",1)[1])
    (d/"palette.rs").write_text(Path("oracle/palette.rs").read_text()+
        section("gltf_motion",'    let skins = json.get("skins")','    let meshes = json.get("meshes")')+"""
    let mut words=vec![joints.len()as u32,skins.len()as u32];
    for j in joints{
        words.extend([j.node,j.parent]);
        for row in j.inverse_bind.0{words.extend(row.map(f32::to_bits));}
    }
    for skin in skin_nodes{
        words.push(skin.len()as u32);
        for pair in skin{words.push(all.iter().position(|p|*p==pair).unwrap()as u32);}
    }
    Ok(words)
}
""")
    (d/"motion.rs").write_text(Path("oracle/motion.rs").read_text()+
        section("gltf_animation","            let factor = if interpolation","            let kind = if track")+"Ok(keys)}\n"+
        section("gltf_animation","fn output_kind(","#[cfg(all(test, debug_assertions))")+
        section("gltf_animation","fn times(","fn named(")+section("gltf_motion","fn preflight(","fn rest("))
    errors=Path("oracle/adapter/materials.rs").read_text().split("fn materials(")[0]
    (d/"materials.rs").write_text(Path("oracle/materials.rs").read_text()+errors+
        section("gltf","#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]","impl PictureSource")+
        section("gltf","fn materials(","fn transform(")+
        "use exact_game_asset::model::Node; use exact_game_core::data::fnv1a;\n")
    demo=(root/"tests/aseprite.rs").read_text()
    timing=section('aseprite/timing','#[derive(Clone, Copy','    fn clip(')
    boundary=section("aseprite/timing","        let mut elapsed","        let mut draft")
    (d/"sprite.rs").write_text(Path("oracle/sprite.rs").read_text()+demo[demo.index("const SHEET:"):demo.index("fn inputs(")]+
        "use exact_game_clips::{Clip,Key,Kind};\nimpl Tag {\n"+section("aseprite/timing","    fn clip(","fn join_track<")+
        timing+"    fn boundaries(&self,sheet:&Sheet,hz:u32)->Result<(u32,Vec<(u32,usize)>),String>{\n"+
        boundary+"Ok((end,starts))}}\n"+section("aseprite","type Rect","fn unsigned(")+
        read("aseprite")[read("aseprite").index("fn unsigned("):]+
        section("aseprite/timing","fn join_track<","pub(crate) fn clips(")+"use std::collections::btree_map::Entry;\n"+
        Path("oracle/adapter/layers.rs").read_text().split("fn join(")[0])
    (d/"walk.rs").write_text(Path('oracle/walk.rs').read_text()+section('disk','fn walk(', '/// The memo:'))
    (d/"budget.rs").write_text(read("gltf_animation_budget")+
        "\nimpl Budget { pub fn spent(&self)->usize {self.used} }\n")
    (d/"model.rs").write_text(section("lib","pub struct Fault","    pub(crate) fn nearest")+"}\n"+
        "mod gltf { use crate::Fault;\n"+section("gltf","pub(crate) fn model_fault","pub(crate) fn geometry")+"}\n"+
        "mod gltf_motion {use crate::Fault;\n"+section("gltf_motion","pub(crate) fn no(","pub(crate) fn build(")+"}\n")

    shutil.copy("oracle/settings.rs",d)
    lookup=section("model_picture","let linear: [f32; 256]", "let level = if")
    scale=section("model_picture","fn resample(","/// Decodes a PNG once, generates")
    (d/"resample.rs").write_text(Path("oracle/resample.rs").read_text()+
        "fn lookup(srgb:bool)->[f32;256]{"+lookup+"linear}\n"+scale)
    pict=(root/'tests/model_pictures.rs').read_text()
    demo=(root/'examples/asset_bake_wasm.rs').read_text()
    shutil.copy("oracle/ktx_errors.rs",d)
    (d/'ktx.rs').write_text(Path('oracle/ktx.rs').read_text()+pict[pict.index('fn build_ktx2('):pict.index('#[test]\nfn bounded_ktx2')]+demo[demo.index('pub extern "C" fn astc_z1_digest'):])

    if name=="grammar":
        doc=Path("oracle/document.rs").read_text()
        (d/"grammar_helpers.rs").write_text(
            doc[doc.index("fn tape("):doc.index("fn sample(")]+
            doc[doc.index("fn glb("):doc.index("pub fn harvest(")]+
            pict[pict.index("fn build_ktx2("):pict.index("#[test]\nfn bounded_ktx2")])
    table=Path("oracle/adapter/document.rs").read_text()
    (d/"messages.rs").write_text(table[table.index("pub const MESSAGES"):])
    f=(root/"src/facts.rs").read_text()
    (d/"other.rs").write_text(Path("oracle/other.rs").read_text()+f[f.index("fn make_pcm16_wav"):f.index("fn read_plant_life_barrel_glb")])
    png=(root/"tests/png.rs").read_text()
    body=png[png.index("const W:"):png.index("#[test]")]+png[png.index("fn rechunk"):png.index("#[test]\nfn every_hostile")]
    (d/"png.rs").write_text(Path("oracle/png.rs").read_text()+body)
    test = (root / "tests/astc_z1.rs").read_text()
    (d / "astc.rs").write_text(Path("oracle/astc.rs").read_text()+test[test.index('pub fn canonical_z1_image'):test.index('#[test]')])
    test = (root / 'tests/wav.rs').read_text()
    test = test[test.index('fn formats()'):].replace('#[test]', '')
    (d / 'wav.rs').write_text(Path('oracle/wav.rs').read_text()+test)
    shutil.copy(f"oracle/{name}.rs", d)
    (d/"adapter").mkdir(exist_ok=True)
    for f in ["wav","inflate","png","bundle","settings"]:
        shutil.copy(f"oracle/adapter/{f}.rs",d/"adapter")
    deps = []
    for folder in [lib / "deps", *lib.glob("build/*/*/out")]:
        deps += ["-L", "dependency=" + str(folder)]
    run("rustc", "--edition=2021", "-O", "-C", "overflow-checks=yes",
        d / (name + ".rs"), "--extern", f"exact_game_asset_bake={lib}/libexact_game_asset_bake.rlib",
        "--extern",f"exact_game_clips_indexed={lib}/libexact_game_clips_indexed.rlib",
        "--extern",f"exact_game_clips={lib}/libexact_game_clips.rlib",
        "--extern",f"exact_game_core={lib}/libexact_game_core.rlib",
        "--extern",f"exact_game_asset={lib}/libexact_game_asset.rlib", *deps, "-L", d, "-l", "static=bake", "-o", d / name)
    return run(d / name)


def subset(unit):
    # Keep complete function bodies. Prune unrelated entry points only for
    # mutation probes to avoid compiling the entire library for each edit.
    decl = re.compile(r'(?m)^(?:@export_abi\n)?(?:pub )?fn (\w+)\(.*(?:\n(?:\t.*|(?=\n)))*')
    funcs = {m[1]: m[0] for m in decl.finditer(unit)}
    assert len(funcs)==len(list(decl.finditer(unit))), "duplicate functions before pruning"
    todo = [key for key in funcs if key.startswith('test_ab_')]
    seen = set()
    while todo:
        key = todo.pop()
        if key not in seen:
            seen.add(key)
            todo.extend(n for n in re.findall(r'\b(\w+)\(',funcs[key]) if n in funcs)
    subset = decl.sub('',unit)+'\n'+'\n'.join(body for k,body in funcs.items() if k in seen)+'\n'


    names = set(re.findall(r'\b[A-Z][A-Z0-9_]+\b', '\n'.join(funcs[k] for k in seen)))
    return re.sub(r'(?m)^const (BASE_\w+): Slice\[u8\]=b".*"$',
                  lambda m: m[0] if m[1] in names else '',subset)


def mutation_suite(src, helpers, experiments):
    """Share unchanged functions, never a mutated callee, across probes."""
    unit = src + helpers
    decl = re.compile(r'(?m)^(?:@export_abi\n)?(?:pub )?fn (\w+)\(.*(?:\n(?:\t.*|(?=\n)))*')
    calls = re.compile(r'\b(\w+)(?=\()')
    bodies = {m[1]:m[0] for m in decl.finditer(unit)}
    declarations=list(decl.finditer(src))
    parents = collections.defaultdict(set)
    for caller, body in bodies.items():
        for callee in calls.findall(body):
            parents[callee].add(caller)
    chunks = [unit]
    for index, (before, after, probes) in enumerate(experiments):
        at=src.index(before)
        root, = [m[1] for m in declarations if m.start()<=at<m.end()]
        todo = [root]
        changed = set()
        while todo:
            name = todo.pop()
            if name not in changed:
                changed.add(name)
                todo.extend(parents[name])
        def rename(m):
            return f"fault{index}_{m[1]}" if m[1] in changed else m[1]
        for name in sorted(changed):
            body = bodies[name]+'\n'
            if name==root:
                assert body.count(before)==1
                body=body.replace(before, after)
            chunks.append(calls.sub(rename,body.replace('@export_abi\n','').replace('pub fn ','fn ',1)))
        # Every original probe already passed on the unmodified library.
        # Each mutant must make at least one of its own probes disagree.
        checks=[]
        for expr in probes.split('\n'):
            if expr.startswith('\treturn '):
                expr=expr[len('\treturn '):]
                modified=calls.sub(rename,expr)
                if modified!=expr:
                    checks.append(f'\tif not ({modified}): return true')
        assert checks, before
        chunks.extend([f'@export_abi\npub fn test_ab_fault_{index}() -> bool:',*checks,'\treturn false\n'])
    return subset('\n'.join(chunks))


def module(name):
    source=Path(name).read_text()
    if name=="vendor/base/007/number.lsrk":
        source=source[:source.index("fn base_scale10(")]+source[source.index("fn base_shift("):]
    if name=="vendor/game/math/vector.lsrk":
        # Angle constructors are not used by the importer.
        source=(source[:source.index("pub fn gm_v2_rotate(")]+
                source[source.index("pub fn gm_cross("):source.index("pub fn gm_axis(")]+
                source[source.index("pub fn gm_q_dot("):])
    if name=="vendor/game/clips/indexed/sample.lsrk":
        return source[source.index("fn gci_kind("):]
    if name=="vendor/game/math/shader_fns.lsrk":
        return source[:source.index("fn gm_utf8(")]
    if name=="vendor/game/asset/facts.lsrk":
        return (source[source.index("@export_abi\npub fn ga_data("):source.index("@export_abi\npub fn ga_decode(")]+
                source[source.index("@export_abi\npub fn ga_data_size("):source.index("// A typed Reader")])
    if name=="vendor/game/asset/bundle.lsrk":
        return source[:source.index("@export_abi\npub fn ga_select(")]+source[source.index("fn ga_bundle_capacity("):]
    if name=="vendor/game/asset/catalogue.lsrk":
        return source[:source.index("@export_abi\npub fn ga_search(")]+source[source.index("fn ga_row("):source.index("fn ga_pool(")]
    if name=="vendor/game/math/definitions.lsrk":
        return re.sub(r'(?m)^pub fn gm_\w+_text\(edit dst: Slice\[u8\]\) -> GMText:\n[^\n]+\n', '', source)
    if name=="vendor/game/math/scalar.lsrk":
        return source[:source.index("pub fn gm_sin(")]
    if name=="vendor/game/clips/indexed/vendor/clips/motion.lsrk":
        return source[:source.index("fn gcx_fract(")]
    if name=="vendor/game/asset/lib.lsrk":
        # Common byte helpers and constants precede the first crate export.
        return (source[:source.index("@export_abi",source.index("pub fn ga_hash("))]+
                source[source.index("@export_abi\npub fn ga_key("):source.index("@export_abi\npub fn ga_frame(")])
    return re.sub(r'(?m)^from "fields.lsrk" import .*$', '', source)


def check_base():
    snapshots = Path(env.get("EXACT3_SNAPSHOTS", "../../base/snapshot"))
    if mode in {"replay","internal","capacity","pictures","followup"} and not snapshots.exists():
        # kmutate copies only the crate to its temporary directory.
        return
    current=max(p for p in snapshots.iterdir() if p.name.isdecimal())
    for f in sorted(Path("vendor/base").rglob("*")):
        if f.is_file():
            rel=Path(*f.parts[3:])
            assert (current/rel).read_bytes()==f.read_bytes(), f"stale base file {f}"
            print(f"{f} equals snapshot {current.name}", file=sys.stderr, flush=True)


check_base()
src = '\n'.join(module(p) for p in Path("modules").read_text().split())
unit = d / "bake.lsrk"
unit.write_text(src)
helpers = "\n"+Path("oracle/replay.lsrk").read_text()+"\n"+Path("oracle/replay_names.lsrk").read_text()
internal=Path("oracle/internal.lsrk").read_text()

def internal_program():
    # Pair private dispatch and invalid-argument checks with the two
    # original vectors that reach the adjacent public cases.
    fixture=gzip.decompress(Path("oracle/vectors.gz").read_bytes()).decode().splitlines()
    controls=[r for r in fixture if r.startswith(("budget 0 0 134217728 0 0 0 7b7d ","bundlefault 0 1 "))]
    assert len(controls)==2
    return subset(src+helpers+"\n"+internal+"\n"+"\n".join(emit(controls).values()))


def picture_program():
    corpus=gzip.decompress(Path("oracle/vectors.gz").read_bytes()).decode().splitlines()
    row=min((r for r in corpus if r.startswith("png 0 2 1 ")),key=len)
    png,rgba=[literal(bytes.fromhex(x)) for x in row.split()[-2:]]
    body=Path("oracle/picture_checks.lsrk").read_text()
    case=f"@export_abi\npub fn test_ab_direct_loan() -> bool:\n\treturn ab_direct_check(src:{png}, rgba:{rgba})\n"
    return subset(src+'\n'+body+'\n'+case)


if mode=="pictures":
    unit.write_text(picture_program())
    laser_test(unit)
    sys.exit()


def capacity_checks():
    # Keep the cold tests of private work tables out of the 1919 public
    # and fixture cases. Seed the repeated operator positions separately.
    plain=Path("oracle/capacity.lsrk").read_text()
    good=d/"capacity.lsrk"
    good.write_text(subset(src+"\n"+plain))
    laser_test(good)
    probes=[]
    for function,case,prefix,op,change,positions in [
        ("ab_inventory","inventory","if state.len<5 or names.len<5"," or "," and ",(1,2,3)),
        ("ab_schedule","schedule","if rows.len/2<n or order.len<n","<","<=",(1,2)),
        ("ab_texture_message","reserved","if code>100:",">",">=",(0,)),
    ]:
        body=re.search(r'(?m)^(?:pub )?fn '+function+r'\(.*(?:\n(?:\t.*|(?=\n)))*',src)[0]
        guard,=[l for l in body.splitlines() if l.strip().startswith(prefix)]
        offsets=[m.start() for m in re.finditer(re.escape(op),guard)]
        name="test_ab_capacity_"+case
        test=re.search(r'(?m)^pub fn '+name+r'\(.*(?:\n(?:\t.*|(?=\n)))*',plain)[0]
        for ordinal in positions:
            offset=offsets[ordinal]
            line=guard[:offset]+change+guard[offset+len(op):]
            variant=function+"_changed_"+str(ordinal)
            mutated=body.replace(guard,line,1).replace("pub fn ","fn ",1).replace(function+"(",variant+"(",1)
            probe=test.replace(name+"(",name+"_"+str(ordinal)+"(").replace(function+"(",variant+"(")
            probes.extend([mutated,"@export_abi",probe])
    bad=d/"bad_capacity.lsrk"
    bad.write_text(subset(src+"\n"+"\n".join(probes)))
    failed=laser_test(bad,negative=True)
    expected=set(re.findall(r"(?m)^pub fn (test_\w+)\(",bad.read_text()))
    assert len(expected)==6 and failed==expected,expected-failed
    return dict(passed=3,refused=len(failed),suite_sha256=hashlib.sha256(good.read_bytes()).hexdigest(),
                mutation_sha256=hashlib.sha256(bad.read_bytes()).hexdigest())


def followup_checks():
    from followup import followup
    return followup(src,helpers,d,emit,subset,mutation_suite,laser_test)


if mode=="followup":
    print(capacity_checks())
    print(followup_checks())
    sys.exit()
if mode=="capacity":
    capacity_checks()
    sys.exit()

if mode=="internal":
    unit.write_text(internal_program())
    laser_test(unit)
    sys.exit()
if mode == "replay":
    rows = gzip.decompress(Path("oracle/vectors.gz").read_bytes()).decode().splitlines()
    groups = env.get("AB_GROUPS","").split()
    if groups:
        rows = [r for r in rows if r.split()[0] in groups]
        assert rows
    program = src + helpers + '\n' + '\n'.join(emit(rows).values())
    if not groups or set(groups).intersection({"animation","bundlefault"}):
        program+="\n"+internal
    unit.write_text(subset(program) if groups else program)
    laser_test(unit)
    sys.exit()
run(laser, "build", unit, "--release", "--lean", "--emit-abi", d / "abi",
    "--static-lib", d / "libbake.a")
# Verify the claimed pin even if a compiler rollout occurs during a run.
assert ("git "+env["K_PIN"][:12]) in (d/"abi/bake.rs").read_text().splitlines()[0]
if mode == 'k':
    sys.exit()
if mode == 'bench':
    print(rust("bench"))
    sys.exit()
report = dict(exact3=env["EXACT3_PIN"], laser=env["K_PIN"], host=platform.platform(),
              rustc=run("rustc", "--version").strip(), source_sha256=hashlib.sha256(src.encode()).hexdigest())
def save():
    (d/"progress.json").write_text(json.dumps(report,indent=2)+"\n")
lean = {}
for arch in ["native64", "wasm32"]:
    v = json.loads(run(laser, "verify", unit, "--lean", "--target="+arch, "--json"))
    assert v["ok"] and v["lean_certify_ok"]
    n = v["lean_approved_sites"]
    lean[arch] = dict(functions=v["total_fns"], approved=n, residual=v["lean_total_sites"]-n)
report["1"] = dict(commands=commands[:], **lean)
save()
commands.clear()
pictures=d/"pictures.lsrk"
pictures.write_text(picture_program())
laser_test(pictures)
report["pictures"]=dict(passed=2,suite_sha256=hashlib.sha256(pictures.read_bytes()).hexdigest())
report["capacity"]=capacity_checks()
report["followup"]=followup_checks()
private=d/"internal.lsrk"
private.write_text(internal_program())
laser_test(private)
report["internal"]=dict(passed=len(re.findall(r"(?m)^pub fn test_",private.read_text())),
                        suite_sha256=hashlib.sha256(private.read_bytes()).hexdigest())
save()
run("rustc","--edition=2021","-O","oracle/escape.rs","-o",d/"escape")
assert run(d/"escape")==Path("escape.lsrk").read_text(), "stale Rust Debug escape table"
vectors = rust("vectors")
fixture = Path("oracle/vectors.gz")
if mode in ("harvest","portable"):
    fixture.write_bytes(gzip.compress(vectors.encode(), mtime=0))
assert gzip.decompress(fixture.read_bytes()) == vectors.encode(), "oracle drift"
cases = emit(vectors.splitlines())
suite = d / "suite.lsrk"
suite.write_text(src + helpers + '\n' + '\n'.join(cases.values()))
laser_test(suite)
a=len(cases)
assert a>0
report["replay"]=dict(parity=a, suite_sha256=hashlib.sha256(suite.read_bytes()).hexdigest())
save()
run(laser, "build", suite, "--target=wasm32", "--lean", "--release", "-o", d / "suite.wasm")
wasm = int(run("node", "oracle/wasm.mjs", d / "suite.wasm"))
assert wasm == a
report["replay"]["wasm"]=wasm
mutants = []
report["replay"]["refused"]=mutants
save()
experiments=[]
for group, before, after in [
        ("bind","cells[i]=item-1","cells[i]=item"),
        ("publish","total+=used[g*2+c]","total+=used[g*2+c]+1"),
        ("publish","rows[6*index]=id","rows[6*index]=id^1"),
        ("publish","let bytes=as_u64(used[2*g]+used[2*g+1])","let bytes=as_u64(used[2*g]+used[2*g+1]+1)"),
        ("sprite","trimmed width or height differs","trimmed height differs"),
        ("facterror","normalization scale ","normalization value "),
        ("factcheck","ticks!=(k==2)","ticks==(k==2)"),
        ("collision","if repeated: continue","if not repeated: continue"),
        ("namecheck","if want==1 and whole:","if want==2 and whole:"),
        ("timeline","prev[index]=first","prev[index]=index"),
        ("getter","if kind==3 and tag==0:","if kind==2 and tag==0:"),
        ("simulation","if row[1]==2:","if row[1]==1:"),
        ("binding","state[7]=base/5","state[7]=base/5+1"),
        ("channel","if track==1: kind=3","if track==1: kind=2"),
        ("bakeissue","have one id, 0x","have one id, 0X"),
        ("bakeissue","failures[found+1]=total[0]","failures[found+1]=0"),
        ("bakeissue"," more than its pool of "," less than its pool of "),
        ("importaction","if (flags&2)!=0: return 16","if (flags&2)==0: return 16"),
        ("admit","if requests[j+3]!=0: continue","if requests[j+3]==0: continue"),
        ("nameerror","as a picture a sprite draws","as a picture a sprite eats"),
        ("bundlefault","invalid baked catalogue: E","bad catalogue: E"),
        ("layoutfault","larger than a layer of ","larger than a page of "),
        ("dispatch","if kinds[i]==5: return 4","if kinds[i]==5: return 3"),
        ("variants","trailer[p+2]=records[3*i+2]","trailer[p+2]=records[3*i+1]"),
        ("variants","keys[order[i]]==keys[order[i+1]]","keys[order[i]]!=keys[order[i+1]]"),
        ("factcheck","return mask|2","return mask|1"),
        ("transaction","counters[2]=n+1","counters[2]=n+2"),
        ("shape","if value==9: dst[p+1]=116","if value==9: dst[p+1]=115"),
        ("layers","if n!=y[0]:","if n==y[0]:"),
        ("bundle","families[3]=1","families[3]=0"),
        ("modeldigest","as_u64(sample)*32768","as_u64(sample)*16384"),
        ("outputs","if ends.len<3: return 0","if ends.len>=3: return 0"),
        ("rig","rows[base+2]=length","rows[base+2]=0"),
        ("rig","if t[name]!=0 and t[name]!=4: return 15","if t[name]==0 and t[name]!=4: return 15"),
        ("pose","if sx==0.0 or sy==0.0","if sx!=0.0 or sy!=0.0"),
        ("palette","if same: return i","if same: return GA_NONE"),
        ("curves","let ratio=seconds/","let ratio=seconds*"),
        ("refusal","selected<=31","selected<31"),
        ("geometry","if dst.len<state[8]: return 252","if dst.len<state[8]: return 255"),
        ("geometry","if inv[9]!=0 and x!=0", "if inv[9]==0 and x!=0"),
        ("motion","if t[meshes]!=5: return 1\n","if t[meshes]==5: return 1\n"),
        ("keytime","ticks[i]=tick\n","ticks[i]=tick+1\n"),
        ("tree","r[2]=as_u32(mesh)","r[2]=as_u32(mesh)^1"),
        ("material","pair[1]=s|(v<<2)","pair[1]=s|(v<<1)"),
        ("memo","if decode: return false","if decode: return true"),
        ("texturekey",'data:b"model-picture-2"', 'data:b"model-picture-3"'),
        ("tagerror","boundary at tick ","boundary on tick "),
        ("tagclip","if track<2: kind=5","if track<2: kind=0"),
        ("animation","if channels!=0: p=ga_put(edit b:dst, p:, v:0)","if channels!=0: p=ga_put(edit b:dst, p:, v:1)"),
        ("ticks","elapsed: u64=500","elapsed: u64=0"),
        ("sprite","f[1]=as_u32(duration)","f[1]=as_u32(duration)+1"),
        ("walk","entry[0]==46","entry[0]==47"),
        ("normalize",'\t\t\tlet value=(ga_float(b:src, p:)-f32_from_bits(facts[9+j]))*scale','\t\t\tlet value=(ga_float(b:src, p:)-f32_from_bits(facts[9+j]))*scale+1.0'),
        ("fittext","if index==0: sizes[1]","if index==5: sizes[1]"),
        ("places4","if rem>half or","if rem>=half or"),
        ("modelstats","facts[3]=facts[3]/3","facts[3]=facts[3]/2"),
        ("animation","marker time is outside the clip","marker time is inside the clip"),
        ("animation","if track>2: return 7+track","if track>2: return 6+track"),
        ("sources","if kind!=0: assets[used-1]=item","if kind==0: assets[used-1]=item"),
        ("makepcm","if packed: delta=1","if packed: delta=0"),
        ("makesheet","if h[18]>dst.len: return 259","if h[18]>dst.len: return 255"),
        ("sheet","let v=(a/n)|","let v=(a/n+1)|"),
        ("directory","s[0]==3 and s[1]==0: s[0]=5","s[0]==2 and s[1]==0: s[0]=5"),
        ("disk","s[2]+=1\n\t\t\ts[3]+=1","s[2]+=1\n\t\t\ts[3]+=2"),
        ("settings","h[10]=t[0]", "h[10]=t[0]+1"),
        ("manifest","h[3]>16384","h[3]>=16384"),
        ("resample","let weight=wx*wy","let weight=wx*wy*0.5"),
        ("pack","dst[0]=64\n\tfor i in 0..<8:","dst[0]=65\n\tfor i in 0..<8:"),
        ("texturefault",'s:b"KTX2 refused: "', 's:b"KTX2 accepted: "'),
        ("ktx","return 100+code\n\t\tstate[7]=header[1]","return 99+code\n\t\tstate[7]=header[1]"),
        ("ktx","if vk==145 or vk==146: enc=3","if vk==172 or vk==146: enc=3"),
        ("transcode","edit info:info.as_mut_slice())!=0: return -1","edit info:info.as_mut_slice())!=0: return -2"),
        ("z1digest","rgba[p]=200","rgba[p]=201"),
        ("budget","seen+=capacity[i]*as_u64(key_width)","seen+=capacity[i]+as_u64(key_width)"),
        ("budget","state[6]=1","state[6]=2"),
        ("access","if t[list]!=5: return 47","if t[list]!=5: return 50"),
        ("json","if b==110:", "if b==111:"),
        ("uri","if s[p+3]==61: pad=1","if s[p+3]==60: pad=1"),
        ("glb","if p!=20: return 44","if p==20: return 44"),
        ("near", "return a[i]<b[i]", "return a[i]>b[i]"),
        ("facts", "s==32767 or", "s==32766 or"),
        ("resolved", "dst[0]=first", "dst[0]=3"),
        ("place", "places[idx*3]=next-1","places[idx*3]=next"),
        ("header", "b.len!=13:", "b.len!=12:"),
        ("zlib", "if sym==256: return 0", "if sym==256: return 1"),
        ("solid", "dst[1]=253", "dst[1]=252"),
        ("wav", "-128)*256", "-128)*255"),
        ("adler", "b+=a\n", "b+=1\n"),
]:
    assert src.count(before)==1, before
    probes = [code for key,code in cases.items() if key.startswith("test_ab_"+group+"_")]
    assert probes
    probe = probes[-1] if group in ("place","pack") else probes[0]
    if group in {"bakeissue","importaction","rig","admit","nameerror","bundlefault","layoutfault","dispatch","tagerror","facterror","variants","tagclip","directory","texturefault","animation","sources","binding","makepcm","makesheet","fittext","places4","timeline","getter","simulation","ktx","channel","transaction","shape","publish","layers","namecheck","collision","factcheck","pose","palette","curves","modelstats","motion","tree","material","memo","texturekey","ticks","sprite","keytime","sheet","normalize","disk","walk","geometry"}:
        probe = "\n".join(probes)
    experiments.append((before,after,probe))
# Run the same faults together to avoid rebuilding shared callees
# dozens of times. Isolate a trapped or inconclusive probe as before.
batch = d / "bad_batch.lsrk"
batch.write_text(mutation_suite(src,helpers,experiments))
failed=laser_test(batch,negative=True)
assert failed.issubset({f"test_ab_fault_{i}" for i in range(len(experiments))})
mutants.extend(x[0] for i,x in enumerate(experiments) if f"test_ab_fault_{i}" not in failed)
save()
print(f"Checking {len(failed)} mutations separately",flush=True)
for index,(before,after,probe) in enumerate(experiments):
    if before in mutants: continue
    bad=d/f"bad_{index}.lsrk"
    mutant = src.replace(before, after, 1) + helpers + '\n' + probe
    bad.write_text(subset(mutant))
    if not laser_test(bad,negative=True):
        raise RuntimeError("survived " + before)
    mutants.append(before)
    save()
assert len(mutants)==len(experiments)==len(set(mutants))
del report["replay"]
report["2"] = dict(commands=[cmd.split(" -L ")[0] for cmd in commands], parity=a, wasm=wasm,
                   vectors=collections.Counter(row.split()[0] for row in vectors.splitlines()),
                   refused=mutants, vectors_sha256=hashlib.sha256(vectors.encode()).hexdigest())
save()
generated=rust("fuzz").splitlines()
assert len(generated)==4
for name,line in zip(["wav","zlib","size","png"],generated):
    accepted,refused=map(int,line.split())
    assert accepted+refused==1000000 and min(accepted,refused)>0
    report["2"]["generated_"+name]=dict(accepted=accepted,refused=refused)
report["2"]["commands"].extend(["rustc oracle/fuzz.rs (linked stock and K)", "$S/fuzz"])
grammar=rust("grammar").splitlines()
assert len(grammar)==5
for name,line in zip(["settings","manifest","json","document","ktx"],grammar):
    accepted,refused=map(int,line.split())
    assert accepted+refused==1000000 and min(accepted,refused)>0
    report["2"]["generated_"+name]=dict(accepted=accepted,refused=refused)
report["2"]["commands"].extend(["rustc oracle/grammar.rs (linked stock and K)", "$S/grammar"])
save()
chains,textured=map(int,rust("textures").split())
assert (chains,textured)==(20,1)
report["2"]["textured_bundles"]=textured
report["2"]["full_chains"]=chains
report["2"]["commands"].extend(["rustc oracle/textures.rs (linked stock and K)", "$S/textures"])
save()
if mode=="portable":
    report["3"] = dict(commands=[], tests=0)
    (d/"portable.json").write_text(json.dumps(report,indent=2)+"\n")
    print(json.dumps(report,indent=2))
    sys.exit()
tests = json.loads(run(sys.executable, "oracle/adapter/run.py"))
report["3"] = dict(mixed=True, qualified=False, packages=tests, skip_k=json.loads((d/"controls.json").read_text()))
Path("evidence.json").write_text(json.dumps(report, indent=2) + '\n')
assert all(item["exit_code"]==0 and item["passed"]>0 for item in tests.values())

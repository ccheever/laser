"""Replay both GPU cases up to and after device I/O, on every host.

The original tests stay unchanged. Separate test binaries reuse their exact
inputs and assertions. The oracle and the mixed run must emit identical
device frames and readback bytes. This does not exercise a GPU driver.
"""
import re

def replay_source(path, case, replacement):
    src=path.read_text()
    setup=src[:src.index('#[test]')]
    start=src.index('fn '+case+'()')
    test=src[start:src.index('\n}',start)+2]
    a=test.index('    let Ok(mut dev)')
    b=test.index('    };',a)+7
    test=test[:a]+test[b:]
    a=test.index('    dev.submit(')
    b=test.index('    let ',test.index('let body = readback.expect(')+1)
    return setup+'#[test]\n'+test[:a]+replacement+test[b:]

def portable(game, base, target, run):
    copies={
        'id_pass':('wgpu_end_to_end_rgba8_id_readback_roundtrip', '''
    let mut bytes=vec![0u8;4*4*4];
    let [..,Command::WriteTexture(texture,rect,range,4,0),
        Command::ReadTexture{texture:source,into:77}]=frame.commands.as_slice() else { panic!() };
    assert_eq!(texture,source);
    assert_eq!((rect.width,rect.height,range.length),(1,1,4));
    let dst=((rect.y*4+rect.x)*4) as usize;
    let start=range.offset as usize;
    bytes[dst..dst+4].copy_from_slice(&frame.bytes[start..start+4]);
    println!("WIRE {:?} {:?}",exact_gpu_device::encode(&frame),bytes);
    let body=ReplyBody::Readback{id:77,width:4,height:4,format:Format::Rgba8Unorm,bytes};
'''),
        'geometry':('seeded_invalid_geometry_refused_and_gpu_frame_validates_cleanly', '''
    let cpu=rasterize_geometry_id(&scene).unwrap();
    let mut owners=ProducerIdTable::new();
    owners.reserve_producer("mesh",1,16).unwrap();
    for i in 1..=7 { owners.register("mesh",Owner::Entity(entity(i)),true).unwrap(); }
    let mut bytes=Vec::new();
    for y in 0..scene.height {
        for x in 0..scene.width {
            let pixel=cpu.pick(x,y,&owners).unwrap().map_or([0;4],
                |hit|exact_game_id_pass::encode_id(hit.id).unwrap());
            bytes.extend_from_slice(&pixel);
        }
    }
    println!("WIRE {:?} {:?}",exact_gpu_device::encode(&frame),bytes);
    let body=ReplyBody::Readback{id:99,width:scene.width,height:scene.height,
        format:exact_gpu_device::Format::Rgba8Unorm,bytes};
''')}
    observations={}
    for module,(case,transport) in copies.items():
        name='portable_'+module
        path=target/'tests'/(name+'.rs')
        path.write_text(replay_source(base/'tests'/(module+'.rs'),case,transport))
        try:
            cmd=['cargo','test','--offline','--locked','-p','exact-game-id-pass',
                 '--test',name,'--',case,'--exact','--nocapture']
            log=run(*cmd,cwd=game)
            assert '1 passed' in log
            wire=re.findall(r'WIRE (\[[0-9, ]+\] \[[0-9, ]+\])',log)
            assert len(wire)==1
            calls=set(re.findall(r'K_CALL\['+case+r'\]\[(\w+)\]',log))
            observations[case]=(wire[0],calls,' '.join(cmd))
        finally:
            path.unlink()
    return observations

# The pinned tests put the entire readback after device construction.
# Keep CPU validation mandatory even if the GPU is unavailable.
GPU_TAIL={'idp_index_room','idp_insert','idp_pick','idp_readback','idp_reply_error',
          'idp_result','idp_image','idp_size_error','idp_table_credit',
          'idp_table_new','idp_table_reserve'}

def cpu_prefix(entries):
    assert GPU_TAIL<=set(entries)
    required=set(entries)-GPU_TAIL
    assert {'idp_scene_wire','idp_validate'}<=required
    return required

def unavailable(output):
    return [s for s in output.splitlines() if s.startswith('DEVICE_')]==['DEVICE_UNAVAILABLE']

def headless_control(game,base,target,run,gpu,geometry,needed):
    """Force just the two device constructors to fail in separate copies."""
    assert unavailable('DEVICE_UNAVAILABLE\n')
    assert not unavailable('DEVICE_AVAILABLE\n') and not unavailable('')
    evidence={}
    for module,case in [('geometry',geometry),('id_pass',gpu)]:
        name='headless_'+module
        path=target/'tests'/(name+'.rs')
        source=(base/'tests'/(module+'.rs')).read_text()
        ctor='pollster::block_on(WgpuDevice::new(Capabilities::default()))'
        assert source.count(ctor)==1
        path.write_text(source.replace(ctor,'Result::<WgpuDevice, ()>::Err(())'))
        try:
            cmd=['cargo','test','--offline','--locked','-p','exact-game-id-pass',
                 '--test',name,'--',case,'--exact','--nocapture']
            output=run(*cmd,cwd=game)
            assert '1 passed' in output
            calls=set(re.findall(r'K_CALL\['+case+r'\]\[(\w+)\]',output))
            required=cpu_prefix(needed[geometry]) if case==geometry else set()
            assert calls==required,(case,calls^required)
            evidence[case]=dict(command=' '.join(cmd),before_device=sorted(calls))
        finally:
            path.unlink()
    return evidence

"""Concrete calls at the adapter's Rust boundary and the K results they use."""
from pathlib import Path
import re


def entries(src, original):
    cases = []

    def add(label, expr, *symbols, rust=None):
        cases.append((label, expr, rust or expr, ['gm_'+s for s in symbols]))

    # Take the unary list from the original, so removing an adapter method
    # from its macro expansion cannot silently remove the check as well.
    for name in re.findall(r'^    (\w+) = \w+;', (original/'lib.rs').read_text(), re.M):
        add(name, f'm::{name}(0.375)', name)
    add('sqrt','m::sqrt(9.)','sqrt')
    for name, args in [('atan2', '0.5,-1.'), ('powf', '3.,1.5'), ('sin_cos','1.')]:
        add(name, f'm::{name}({args})', name)
    for name, symbol, args in [
        ('exact_lerp','lerp','1.,7.,0.25'), ('pose::exact_pose_mix','pose_mix','2.,8.,0.75'),
        ('exact_colour_weight','weight','0.75'), ('exact_colour_channel','colour_channel','1,7,128'),
        ('exact_colour','colour','0xab0099ff,0xff886644,0.25')]:
        add('mix::'+name, f'm::mix::{name}({args})', symbol)
    for name, args in [
        ('f32','17'), ('u32','4.5'), ('min','-2.,3.'), ('max','-2.,3.'),
        ('select','1.,3.,true'), ('typed_length','"a 1.0f32"'), ('typed::<12>','"a 1.0f32"'),
        ('length','&["a","é"]'), ('joined::<8>','&["a","é"]')]:
        add('shader::'+name, f'm::shader_fns::{name}({args})', 'part' if name.startswith(('length','joined')) else name.split(':')[0])
    for name in ['typed_length','typed::<4100>']:
        add('shader::window::'+name, f'm::shader_fns::{name}(&("x".repeat(4093)+" 1.0f32"))','stream')
    # The Rust macro expands the ramp and sampling invocations independently.
    for name, args in re.findall(r'pub fn (ramp_height|exact_track_\w+)\(([^)]*)\)',
                                 (src/'shader_fns.rs').read_text()):
        values = {'f32':'0.5', 'u32':'1', 'bool':'true'}
        a = ','.join(values[arg.split(':')[1]] for arg in args.split(','))
        module = 'ramp' if name=='ramp_height' else 'sampling'
        add(name, f'm::shader_fns::{name}({a})', name, rust=f'{module}::{name}({a})')

    for name, want in [('mix','m::mix::TEXT'), ('pose','m::mix::pose::TEXT'),
                       ('sampling','sampling::TEXT'), ('ramp','ramp::TEXT'),
                       ('track','m::shader_text!(m::mix::TEXT,sampling::TEXT)')]:
        add('materialize::'+name, f'generated("{name}")', 'shader_set', rust=want+'.as_bytes()')

    for ty, prefix, a, b, arr in [
        ('f32','lerp','3f32','8f32','f32'), ('u8','channel','2u8','8u8','u8'),
        ('Vec2','v2_lerp','v','w','f32'), ('Vec3','v3_lerp','x','y','f32'),
        ('Quat','q_lerp','q','h','q'), ('Pose','pose_lerp','p','r','pose')]:
        add(ty+'.lerp',f'{a}.lerp({b},0.25)',prefix)
        add(ty+'[].lerp',f'[{a},{b}].lerp([{b},{a}],0.25)','array_'+arr)
    add('nested.lerp','[[2u8,9]].lerp([[1,2]],0.5)','array_u8')
    for ty, prefix, a, b in [('Vec2','v2','v','w'), ('Vec3','v3','x','y'),
                             ('Quat','q','q','h'), ('Pose','pose','p','r')]:
        def method(name, expr, *symbols):
            add(ty+'.'+name, expr, *symbols)
        method('eq', f'{a}=={b}', prefix+'_eq')
        method('default', ty+'::default()', prefix+'_default')
        method('fmt', f'format!("{{:?}}",{a})', 'shape','field')
        method('shape', f'layout::<{ty}>()', 'shape','field')
        method('about', f'about::<{ty}>()', 'about','shape')
        method('encode', f'exact_game_data::encode(&{a})',prefix+'_encode')
        method('decode', f'{ty}::decode(&mut Reader::new(&[0x41;40])).unwrap()',
               'decode',prefix+'_value')
        if ty in ('Vec2','Vec3'):
            for name, expr in [('add','A+B'), ('sub','A-B'), ('mul','A*B'),
                               ('scale','A*2.'), ('div','A/3.'), ('neg','-A'),
                               ('length','A.length()'), ('dot','A.dot(B)'),
                               ('length_squared','A.length_squared()'), ('unit','A.normalize_or_zero()'),
                               ('add_assign','{let mut t=A;t+=B;t}'),
                               ('sub_assign','{let mut t=A;t-=B;t}'),
                               ('scale_assign','{let mut t=A;t*=2.;t}')]:
                method(name,expr.replace('A',a).replace('B',b),prefix+'_'+name.replace('_assign',''))
    for tag in range(3):
        add(f'Pose.child.{tag}',f'child_of::<Pose>({tag})','about','shape')
    for tag in [1,2]:
        add(f'Pose.default_bytes.{tag}',f'default_bytes_of::<Pose>({tag})','default_bytes')
    for name, expr in [
        ('v2_rotate','v.rotate(0.5)'), ('cross','x.cross(y)'), ('axis','Quat::from_axis_angle(Vec3::Z,1.)'),
        ('columns','Quat::from_columns(Vec3::X,Vec3::Y,Vec3::Z)'), ('q_length','q.length()'),
        ('q_unit','q.unit()'), ('q_normalize','q.normalize()'), ('q_inverse','q.inverse()'),
        ('q_dot','q.dot(h)'), ('q_rotate','q.rotate(x)'), ('q_mul','q*h'),
        ('keeps_bits','p.admission_keeps_bits()'), ('admitted','p.admitted()'),
        ('transform','p.transform(y)'), ('compose','p.compose(r)'),
        ('between','Pose::between(p,r,0.5,false)'),
        ('between_unsigned','Pose::between_unsigned(p,r,0.5,false)'),
        ('between_as_given','Pose::between_as_given(p,r,0.5,true)')]:
        add(name,expr,name)
    # Private lookup reached by the original unit test.
    add('near_unit_scale','m::near_unit_scale(1.)','near_scale',rust='reference_near(1.)')
    assert len({r[0] for r in cases}) == len(cases)
    body=(src/'lib.rs').read_text().split('#[cfg(test)]\nmod tests')[0] + (src/'shader_fns.rs').read_text()
    body+=(Path(__file__).parent/"materialize.rs").read_text()
    missing=set(re.findall(r'\bgm_\w+',body)) - {sym for *_, syms in cases for sym in syms}
    assert not missing, ('adapter calls without controls',missing)
    return cases

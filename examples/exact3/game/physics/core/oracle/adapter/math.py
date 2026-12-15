"""Shared signature and packing table for interception and forwarding."""
# Name, argument types / flattening, result, fallible.
ops=[
('check_subnormals','','()',True),
('check_finite','f','f',True),
('check_vec2','v','v',True),
('check_vec3','w','w',True),
('canonical_quat','q','q',True),
('check_pose','p','p',True),
('orthonormal','q','q',False),
('rotation_about_axis','wf','q',False),
('gravity_bucket','wwf','i32',True),
('norm_zero','f','f',False),
('det_min','ff','f',False),
('det_max','ff','f',False),
('combine_restitution','ff','f',False),
('combine_friction','ff','f',False),
('tangent_2d','v','v',False),
('clamp_ordered','fff','f',False),
('compute','fff','c',False),
('joint_coefficients','ffff','c',True),
('contact_bias','ffffffr','f',False),
('support_chord_error','ffffs','f',False)]
types={'v':'Vec2','w':'Vec3','p':'Pose','q':'Quat','c':'SoftCoeffs','f':'f32',
       'r':'(f32,bool)','s':'[(f32,f32);2]'}
fields={'v':['x','y'],'w':['x','y','z'],'q':['x','y','z','w'],
        'c':['mass_scale','impulse_scale','bias_rate'],'p':['translation','rotation','scale']}
def pack(t,x):
    if t=='f': return [x+'.to_bits()']
    if t=='i32':return [x+' as u32']
    if t=='()':return []
    if t=='r':return [x+'.0.to_bits()',x+'.1 as u32']
    if t=='s':return [f'{x}[{i}].{j}.to_bits()' for i in range(2) for j in range(2)]
    return sum((pack('wqw'[i] if t=='p' else 'f',x+'.'+n) for i,n in enumerate(fields[t])),[])
def unpack(t,idx):
    if t=='f':return f'f32::from_bits(y[{next(idx)}])'
    if t=='i32':return 'y[0] as i32'
    if t=='()':return '()'
    return types[t]+'{'+','.join(n+':'+unpack('wqw'[i] if t=='p' else 'f',idx)
                                 for i,n in enumerate(fields[t]))+'}'
def generate(harvest):
    code='use exact_game_math::{Vec2,Vec3,Quat,Pose};\n'
    if harvest:code+='use exact_game_physics_core::{self as stock,StepError};\n'
    else:code+='use crate::{StepError,ffi};\n'
    code+="""
#[derive(Debug,PartialEq,Clone,Copy)]
pub struct SoftCoeffs{pub mass_scale:f32,pub impulse_scale:f32,pub bias_rate:f32}
impl SoftCoeffs{pub const HARD:Self=Self{mass_scale:1.,impulse_scale:0.,bias_rate:0.};}
"""
    for op,(name,args,result,fallible) in enumerate(ops):
        ty=types.get(result,result)
        if fallible:ty=f'Result<{ty},StepError>'
        params=','.join(f'a{i}:{types[t]}' for i,t in enumerate(args))
        if name=='compute':code+='impl SoftCoeffs {'
        code+=f'pub fn {name}({params})->{ty}{{\n'
        xs=sum((pack(t,f'a{i}') for i,t in enumerate(args)),[])
        if op==0: xs=['std::hint::black_box(0x00800000)','std::hint::black_box(0x00400000)']
        if op==17:xs.append(xs.pop(1))
        code+='let x=['+','.join(xs)+'];\n'
        if harvest:
            ref='SoftCoeffs::' if op==16 else ''
            call='stock::'+ref+name+'('+','.join(f'a{i}' for i in range(len(args)))+')'
            if op in (10,11,12):
                code+=f'if a0.is_nan()||a1.is_nan() {{crate::vector({op},&x,8,&[]);return {call};}}'
            code+=f'let answer={call};\n'
            if fallible:code+='if let Err(e)=answer {crate::vector('+str(op)+',&x,crate::err(e),&[]);return Err(e);} let a=answer.unwrap();'
            else:code+='let a=answer;'
            code+=f'crate::vector({op},&x,0,&['+','.join(pack(result,'a'))+']);'
            out='a'
            if result=='c':out='SoftCoeffs{mass_scale:a.mass_scale,impulse_scale:a.impulse_scale,bias_rate:a.bias_rate}'
        else:
            code+=f'let mut y=[0;10]; let status=ffi::pc_math({op},&x,&mut y).unwrap();'
            if fallible:code+='if status!=0{return Err(crate::pc_error(status));}'
            else:code+='assert_eq!(status,0);'
            out=unpack(result,iter(range(10)))
        code+=(f'Ok({out})' if fallible else out)+'}\n'
        if op==16:code+='}\n'
    return code

"""Field projections for the saved-row ABI. Rust supplies schema reflection."""
from .settings import config,replace
import re
# These names only address Rust fields. The wire widths, option slots,
# ordering checks, float encoding and error cursor live in schema.lsrk.
fields={
'MotionKind':'code:u8','CcdMode':'code:u8','EntityKey':'index:u32 generation:u32',
'Material':'friction:f32 restitution:f32','ShapeRef':'table_kind:u32 ordinal:u32',
'KinematicTarget':'pose:Pose active:u32','RollingResistance':'arm:f32',
'PhysicsConfig':' '.join(n+(':f32' if i<8 else ':u32') for i,n in enumerate(config)),
'Pair':'low:EntityKey high:EntityKey',
'ManifoldKey':'low:EntityKey high:EntityKey low_subshape:u32 high_subshape:u32',
'Impact':'substep:u32 toi_bits:u32 low:EntityKey high:EntityKey low_subshape:u32 high_subshape:u32 normal:3*f32 impulse:f32',
'RebuildState':'pending:u8 reserved:3*u8 upper_key:EntityKey cursor:ManifoldKey',
'AcceptedSettings':'config:PhysicsConfig gravity:3*f32',
'SolverDiagnostics':'degraded_narrowphase:u64 clamped_ccd:u64 accepted_settings:?AcceptedSettings accepted_shape_table:?u64',
'Pose':'translation:Vec3 rotation:Quat scale:Vec3','Vec3':'x:f32 y:f32 z:f32','Quat':'x:f32 y:f32 z:f32 w:f32'}
for d in (2,3):
    dim=str(d)+'D'
    v=f'{d}*f32'
    a='f32' if d==2 else '3*f32'
    inertia='f32' if d==2 else '6*f32'
    fields['RigidBody'+dim]='motion_kind:u8 ccd_mode:u8 reserved:2*u8 gravity_scale:f32 linear_damping:f32 angular_damping:f32'
    fields['Velocity'+dim]=f'linear:{v} angular:{a} quiet_ticks:u16 flags:u16'
    fields['Forces'+dim]=f'force:{v} torque:{a}'
    fields['MassProps'+dim]=f'local_centre:{v} inv_mass:f32 inv_inertia:{inertia}'
    fields['Gravity'+dim]=f'acceleration:{v}'
    fields['ManifoldMeta'+dim]=f'normal:{v} count:u8 reserved:3*u8 features:{2 if d==2 else 4}*2*u32'
    fields['ManifoldImpulse'+dim]='jn:2*f32 jt:2*f32' if d==2 else 'jn:4*f32 jt1:4*f32 jt2:4*f32'
    fields['Joint'+dim]=f'endpoints:2*EntityKey anchors:2*{v} rest_length:f32 hertz:f32 damping_ratio:f32'
    fields['JointImpulse'+dim]='impulse:f32'

def binding(name,row):
    values=[]
    def project(t,obj):
        if t.startswith('?'):
            index=len(values)
            values.append(f'u64::from({obj}.is_some())')
            child=project(t[1:],obj+'.unwrap_or_default()')
            return f'if x[{index}]==0{{None}}else{{Some({child})}}'
        if '*' in t:
            count,inner=t.split('*',1)
            return '['+','.join(project(inner,f'{obj}[{j}]') for j in range(int(count)))+']'
        if t in fields:
            parts=[]
            for item in fields[t].split():
                key,ty=item.split(':')
                parts.append(key+':'+project(ty,obj+'.'+key))
            return t+'{'+','.join(parts)+'}'
        index=len(values)
        values.append(f'u64::from({obj}'+('.to_bits()' if t=='f32' else '')+')')
        return f'f32::from_bits(x[{index}] as u32)' if t=='f32' else f'x[{index}] as {t}'
    result=project(name,'self')
    return '''
impl Named for %s { const NAME:&'static str=reflection::%s::NAME; }
impl SavedField for %s { const INLINE:bool=true; }
impl Data for %s {
    fn shape()->Shape{reflection::%s::shape()}
    fn about()->About{reflection::%s::about()}
    fn encode(&self,w:&mut Writer){
        let mut bytes=[0;96];
        let n=crate::ffi::pc_row_encode(%d,&[%s],&mut bytes).unwrap();
        w.raw(&bytes[..n as usize]);
    }
    fn decode(r:&mut Reader)->Result<Self,DecodeError>{
        let base=r.position();
        let mut x=[0;20];
        let s=crate::ffi::pc_row_decode(%d,&r.rest()[..r.rest().len().min(96)],&mut x).unwrap();
        r.take(s.pos as usize)?;
        match s.code{
            0=>Ok(%s),
            1=>Err(DecodeError::End{at:base+s.at as usize}),
            2=>Err(DecodeError::Invalid{at:base+s.at as usize,what:"a bool"}),
            3=>Err(DecodeError::Invalid{at:base,what:"expected canonical impact impulse"}),
            _=>unreachable!()
        }
    }
}
'''%(name,name,name,name,name,name,row,','.join(values),row,result)

def overlay(s):
    # Derive the original game/data descriptors in a private namespace.
    # Its row codecs are not in the world and are never used by the shim.
    metadata=s[s.index('macro_rules! row'):s.index('/// How a step obtained')]
    # Keep metadata for Impact under its wire name, without duplicate impls.
    metadata=metadata[:metadata.index('        /// A strike')]+metadata[metadata.index('    };\n}\nimpact!'):]
    metadata=metadata.replace('row!(ImpactWire,','row!(Impact,')
    metadata=metadata.replace('"exact.physics.config", []','"exact.physics.config", [Default]')
    s=s[:s.index('        impl Data for Impact')]+s[s.index('    };\n}\nimpact!'):]
    s=s.replace('row!(ImpactWire, "exact.physics.impact", [Default], { $($field: $ty),* });','')
    s=s.replace('PartialEq, Data','PartialEq')
    s=re.sub(r'(?m)^\s*#\[data\(.*?\)\]\n','\n',s)
    s=replace(s,'fn default()', '''
        let mut x=[0;7];
        crate::ffi::pc_rigid_default(&mut x).unwrap();
        Self{motion_kind:x[0] as u8,ccd_mode:x[1] as u8,reserved:[x[2] as u8,x[3] as u8],
             gravity_scale:f32::from_bits(x[4]),linear_damping:f32::from_bits(x[5]),angular_damping:f32::from_bits(x[6])}''')
    s+='\nuse exact_game_math::{Vec3,Quat};\n#[allow(dead_code)] mod reflection { use super::*;\n'+metadata+'\n}\n'
    from pathlib import Path
    ids=dict(re.findall(r'const PC_ROW_(\w+): u32=(\d+)',(Path(__file__).resolve().parents[2]/'schema.lsrk').read_text()))
    for name in fields:
        if name not in ['Vec3','Quat','Pose']:s+=binding(name,int(ids[name.upper()]))
    return s

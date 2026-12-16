"""Encode the ABI words in the declaration order, preserving float bits."""
limits="max_bodies max_colliders max_active_pairs max_manifolds max_touching_pairs max_joints max_substeps max_iterations max_relaxation_iterations max_constraint_rows max_ccd_advances max_impacts max_scratch_bytes max_entity_slots max_map_row_slots rebuild_keys_per_tick".split()
config="dt contact_hertz contact_damping_ratio slop max_push_out_speed restitution_threshold linear_sleep_speed angular_sleep_speed substeps velocity_iterations relaxation_iterations quiet_ticks".split()
errors={10:'solver iteration limits',11:'rebuild_keys_per_tick',12:'dt',13:'substeps',15:'dt / substeps',
        **dict(enumerate(config[2:8],17)),23:'contact coefficients',24:'velocity_iterations',27:'quiet_ticks'}
capacities={14:limits[6],25:limits[7],26:limits[8]}
def pack(fields,prefix):
    return ','.join(prefix+'.'+n+('.to_bits()' if n in config[:8] else '') for n in fields)
def unpack(fields,op,inputs):
    body=f'let mut y=[0;16]; assert_eq!(crate::ffi::pc_settings({op},&[{inputs}],&mut y).unwrap(),0);Self{{'
    for i,n in enumerate(fields):
        v=f'y[{i}]'
        if n in config[:8]:v=f'f32::from_bits({v})'
        body+=n+':'+v+','
    return body+'}'
def record():
    code="""
trait Capture {fn observed(&self,l:&Limits)->Result<(),StepError>;}
impl Capture for PhysicsConfig {
    fn observed(&self,l:&Limits)->Result<(),StepError>{
        let answer=self.validate(l);
        let x=[%s,%s];
        match answer{
            Ok(())=>vector(24,&x,0,&[]),
            Err(StepError::FrequencyRange(r))=>{assert_eq!(r.field,"contact_hertz");vector(24,&x,16,&[r.max_hz().to_bits()])},
"""%(pack(limits,'l'),pack(config,'self'))
    for n,label in errors.items():code+=f'Err(StepError::Invalid("{label}"))=>vector(24,&x,{n},&[]),\n'
    for n,label in capacities.items():code+=f'Err(StepError::Capacity{{field:"{label}",required,limit}})=>vector(24,&x,{n},&[required as u32,limit as u32]),\n'
    return code+"""
            _=>panic!("unknown validation result {answer:?}"),
        }
        answer
    }
}
fn defaults(){
    let c=PhysicsConfig::default();
    let l=Limits::default();
    vector(20,&[],0,&[%s]);
    vector(22,&[],0,&[%s]);
    for (a,b,z) in [(0,0,0),(4,6,4),(128,16,3),(10000,4000,20),(u32::MAX,2,1),(1,u32::MAX,u32::MAX)]{
        let l=Limits::sized(a,b,z);
        vector(21,&[a,b,z],0,&[%s]);
    }
    for l in [Limits{max_iterations:0,..l},Limits{max_substeps:0,..l},Limits{rebuild_keys_per_tick:0,..l},l]{
        let code=match l.validate(){
            Ok(())=>0, Err(StepError::Invalid("solver iteration limits"))=>10,
            Err(StepError::Invalid("rebuild_keys_per_tick"))=>11, other=>panic!("{other:?}")
        };
        vector(23,&[%s],code,&[]);
        let _=c.observed(&l);
    }
}
"""%(pack(limits,'l'),pack(config,'c'),pack(limits,'l'),pack(limits,'l'))
def validate(op,src):
    code=f'let mut y=[0;2];match crate::ffi::pc_settings({op},&[{src}],&mut y).unwrap(){{0=>Ok(()),'
    for n,label in errors.items():code+=f'{n}=>Err(StepError::Invalid("{label}")),'
    for n,label in capacities.items():code+=f'{n}=>Err(StepError::Capacity{{field:"{label}",required:y[0].into(),limit:y[1].into()}}),'
    return code+'''16=>Err(StepError::FrequencyRange(FrequencyRange{field:"contact_hertz",max_hz_bits:y[0]})),_=>unreachable!()}'''
def replace(code,marker,body,start=0):
    at=code.index('{',code.index(marker,start))
    level=1
    end=at+1
    while level:
        level+=int(code[end]=='{')-int(code[end]=='}')
        end+=1
    return code[:at+1]+body+code[end-1:]
def overlay(code):
    code=limits_codec(code)
    code=replace(code,'pub fn max_hz(', 'crate::ffi::pc_max_hz(self.max_hz_bits).unwrap()')
    code=replace(code,'pub fn capacity(', """
        let r=crate::ffi::pc_capacity_error(0,required,limit.into()).unwrap();
        match r.tag {
            0=>Ok(()),
            7=>Err(StepError::Capacity{field:[field][r.field as usize],required:r.required,limit:r.limit}),
            _=>unreachable!()
        }""")
    code=replace(code,'fn default(',unpack(limits,20,''))
    code=replace(code,'fn sized(',unpack(limits,21,'bodies,contacts,swept'))
    code=replace(code,'fn validate(',validate(23,pack(limits,'self')))
    at=code.index('impl Default for PhysicsConfig')
    code=replace(code,'fn default(',unpack(config,22,''),at)
    return replace(code,'fn validate(',validate(24,pack(limits,'limits')+','+pack(config,'self')),at)

def limits_codec(code):
    """Project a fixed row through K, leaving schema reflection to game/data."""
    begin=code.index('#[repr(C)]',code.index('pub fn capacity('))
    end=code.index('impl Default for Limits')
    metadata=code[begin:end].replace('struct Limits','struct PcLimitsMetadata')
    public=code[begin:end].replace(', Data)]',')]')
    public=public.replace('#[data(name = "exact.physics.limits")]','')
    values=pack(limits,'self')
    fields=','.join(f'{field}:f[{i}] as u32' for i,field in enumerate(limits))
    codec="""
use exact_game_data::{DecodeError,Writer,Reader,Shape,About,SavedField,Named};
impl Named for Limits { const NAME: &'static str=PcLimitsMetadata::NAME; }
impl SavedField for Limits { const INLINE:bool=true; }
impl Data for Limits {
    fn shape()->Shape{PcLimitsMetadata::shape()}
    fn about()->About{PcLimitsMetadata::about()}
    fn encode(&self,w:&mut Writer){
        let mut bytes=[0;64];
        let n=crate::ffi::pc_row_encode(17,&[%s].map(u64::from),&mut bytes).unwrap();
        assert_eq!(n,64);
        w.raw(&bytes);
    }
    fn decode(reader:&mut Reader)->Result<Self,DecodeError>{
        let base=reader.position();
        let mut f=[0;16];
        let r=crate::ffi::pc_row_decode(17,&reader.rest()[..reader.rest().len().min(64)],&mut f).unwrap();
        reader.take(r.pos as usize)?;
        if r.code==1{return Err(DecodeError::End{at:base+r.at as usize})}
        assert_eq!(r.code,0);
        Ok(Self{%s})
    }
}
"""%(values,fields)
    return code[:begin]+metadata+public+codec+code[end:]

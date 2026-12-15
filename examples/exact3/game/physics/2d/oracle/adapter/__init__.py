from pathlib import Path
import re,shutil

def replace(src,module,name,body):
    path=src/(module+'.rs')
    code=path.read_text()
    matches=list(re.finditer(r'\bfn '+name+r'\b',code))
    assert len(matches)==1,(module,name)
    start=code.index('{',matches[0].end())+1
    depth=1
    end=start
    while depth:
        depth+=(code[end]=='{')-(code[end]=='}')
        end+=1
    path.write_text(code[:start]+'\n'+body+'\n'+code[end-1:])

def patch(src,module,old,new):
    path=src/(module+'.rs')
    code=path.read_text()
    assert code.count(old)==1,(module,old)
    path.write_text(code.replace(old,new))

def adapt(src):
    shutil.copyfile(Path(__file__).with_name('bridge.rs'),src/'k.rs')
    patch(src,'lib','mod assembly;', 'mod k;\nmod assembly;')
    replace(src,'lib','cross','k::p2_cross(k::v(a),k::v(b)).unwrap()')
    for name in ['rotate','unrotate']:
        replace(src,'lib',name,f'k::unpack(k::p2_{name}(k::v(r),k::v(v)).unwrap())')
    replace(src,'geometry','validate','''
        for (chain,records) in [(false,polygons),(true,chains)] {
            for record in records {
                let code=k::p2_validate(&k::words(record),chain).unwrap();
                match code {
                    0=>{},
                    1=>return Err(StepError::Invalid("nonfinite scalar")),
                    2=>return Err(StepError::Invalid("shape vertices")),
                    3=>return Err(StepError::Invalid("convex winding")),
                    _=>unreachable!()
                }
            }
        }
        Ok(())''')
    replace(src,'body','basis','k::unpack(k::p2_basis(k::q(q)).unwrap())')
    replace(src,'body','awake','''k::p2_awake(self.rigid.motion_kind.into(),self.saved.flags.into(),
        k::v(vec2(self.force.force)),self.force.torque,self.target.is_some()).unwrap()''')
    replace(src,'body','moving_prescription','''k::p2_moving(self.target.is_some(),
        k::v(self.prescribed_linear),self.spin).unwrap()''')
    replace(src,'body','sweep_motion','''let r=k::p2_sweep_motion(self.target.is_some(),
        k::v(self.prescribed_linear),k::v(self.v),k::v(vec2(self.mass.local_centre)),radius).unwrap();
        (k::unpack(r.v),r.radius)''')
    replace(src,'body','accelerate','''let r=self.rigid;
        let vel=k::P2Velocity {v:k::v(self.v), spin:self.spin};
        let a=k::p2_accelerate(r.motion_kind.into(),vel,k::v(g),r.gravity_scale,k::v(vec2(self.force.force)),
            self.force.torque,self.mass.inv_mass,self.mass.inv_inertia,r.linear_damping,r.angular_damping,h).unwrap();
        self.v=k::unpack(a.v);
        self.spin=a.spin;''')
    replace(src,'body','sync','''let r=k::p2_sync(k::v(self.origin()),k::q(self.pose.rotation),
        k::v(vec2(self.mass.local_centre)),k::v(vec2(self.saved.linear)),self.saved.angular,
        self.dynamic(),self.mass.inv_inertia>0.).unwrap();
        k::write(self,r);''')
    replace(src,'body','drift','''let r=k::p2_drift(&k::motion(self),k::v(vec2(self.mass.local_centre)),
        self.target.is_some(),k::v(self.prescribed_linear),self.rigid.ccd_mode & !NO_SLEEP == CcdMode::SWEPT,h).unwrap();
        k::write(self,r);
        Ok(())''')
    replace(src,'body','planar','''match k::p2_planar(&k::pose(p)).unwrap() {
        0=>Ok(Pose {translation:Vec3::new(k::pc_norm_zero(p.translation.x).unwrap(),
            k::pc_norm_zero(p.translation.y).unwrap(),k::pc_norm_zero(p.translation.z).unwrap()),
            rotation:k::quat(k::p2_canonical(k::q(p.rotation)).unwrap()),scale:p.scale}),
        1=>Err(StepError::Invalid("nonfinite scalar")),
        2=>Err(StepError::Invalid("quaternion")),
        3=>Err(StepError::Invalid("rigid pose")),
        _=>unreachable!()
    }''')
    from .solver import solver
    solver(src)
    from .geometry import geometry
    geometry(src)
    from .phase import phase
    phase(src)

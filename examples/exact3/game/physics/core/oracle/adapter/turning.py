from pathlib import Path
from .settings import replace
def overlay(src):
    p=src/'tier_sweep_paths.rs'
    code=p.read_text()
    code=code.replace('(p.body.rigid.ccd_mode | q.body.rigid.ccd_mode) & !NO_SLEEP == CcdMode::SWEPT','pc_abi::pc_swept(p.body.rigid.ccd_mode.into(),q.body.rigid.ccd_mode.into()).unwrap()')
    a=code.index('            let rest = |bound: &Aabb|')
    b=code.index('\n        });',a)
    code=code[:a]+'''
            let pack=|(id,t):&(u32,Aabb)|[t.min.x.to_bits(),*id,t.min.y.to_bits(),t.min.z.to_bits(),t.max.x.to_bits(),t.max.y.to_bits(),t.max.z.to_bits()];
            pc_abi::pc_path_less(&pack(a),&pack(b)).unwrap()'''+code[b:]
    a=code.index('            let sign = if a.dot(q)')
    b=code.index('\n        }\n    }\n    Ok(move |n|',a)
    code=code[:a]+'''
            let quat=|q:exact_game_math::Quat|pc_abi::GMQuat{x:q.x,y:q.y,z:q.z,w:q.w};
            angular+=pc_abi::pc_snap_angle(quat(a),quat(q),reach[j],carrier.map_or(0.,|c|c.1.offset.length())).unwrap();'''+code[b:]
    code=code.replace('Ok(move |n| -wide::lower(-(relative.dot(wide_vector(n)).max(0.) + angular)))','''
    let point=|v:wide::Point|{let [x,y,z]=v.0;pc_abi::PcPoint{x,y,z}};
    Ok(move |n|pc_abi::pc_snap_charge(&point(relative),&point(wide_vector(n)),angular).unwrap())''')
    a=code.index('    if !error.is_finite()',code.index('fn prescribed_end'))
    b=code.index('\n}',a)
    code=code[:a]+'''
    let (ok,_steps)=pc_terminal(from,end,error,|t,first|{
        let bodies=at(t)?;
        let fail=first && last && gap(bodies.map(|mut b|{b.pose=b.target.unwrap_or(b.pose);b}))<0.;
        Ok::<_,StepError>((if fail{0.}else{gap(bodies)},fail))
    })?;
    #[cfg(test)]{*work+=_steps;}
    Ok(ok)'''+code[b:]
    a=code.index('    let from = clock + elapsed;',code.index('fn turning_cells'))
    b=code.index('    let certify = ',a)
    code=code[:a]+code[b:]
    a=code.index('        let mut room =',code.index('fn turning_cells'))
    b=code.index('\n}',a)
    code=code[:a]+'''
        let safe=pc_abi::pc_turn_safe(pc_v(n),pc_v(a[0].origin()),pc_v(a[1].origin()),pc_v(z[0].origin()),pc_v(z[1].origin()),
            start_gap,depth,snap(n),speed,dt,radius).unwrap();
        (safe,gap(&z),start_gap)
    };
    let mut c=pc_abi::pc_turn_begin(clock,elapsed,end,depth).unwrap();
    let mut a=initial;
    while c.action!=0{
        if c.action==3{a=at(c.lo)?;}
        let z=at(c.hi)?;
        let (safe,endpoint,start)=certify(a,z,c.dt);
        if c.action==1 && safe{a=z;}
        c=pc_abi::pc_turn_step(&c,safe,endpoint,start).unwrap();
    }
    Ok(c.result)'''+code[b:]
    p.write_text(paths(code)+'\n'+Path(__file__).with_name('terminal.rs').read_text())

def paths(code):
    start=code.index('    let gap = |dir:',code.index('fn attach('))
    stop=code.index('    let wm =',start)
    code=code[:start]+code[stop:]
    start=code.index('    anchor.gap = gap(dir);')
    stop=code.index('\n    anchor\n',start)
    code=code[:start]+'''
    let principal=wide::Anchor::principal(dir);
    let heights=[dir,principal,axis].map(|dir|{
        let n=wide::rotate_unit(owner.pose.rotation,dir);
        [m.authored_support(mp,mobile,owner.pose.translation,n),
         w.authored_support(wp,obstacle,owner.pose.translation,-n)]
    });
    let point=|v:wide::Point|{let [x,y,z]=v.0;pc_abi::PcPoint{x,y,z}};
    let mut out=pc_abi::PcAnchor::default();
    pc_abi::pc_attachment(&mut out,&point(dir),&point(principal),&point(axis),heights.as_flattened(),slop).unwrap();
    anchor.normal=wide::Point([out.normal.x,out.normal.y,out.normal.z]);
    anchor.gap=out.gap;
    anchor.depth=out.depth;'''+code[stop:]
    start=code.index('            if body.p == p.body.p')
    stop=code.index('\n        }\n        Ok(())',start)
    code=code[:start]+'''
            let mut margin=[0.];
            let same=body.p==p.body.p && body.rot==p.body.rot;
            let start=match pc_abi::pc_path_stage(same,pc_xyz(travel),angle,p.body.radius,&mut margin).unwrap(){
                0=>continue,
                1=>p.placed.bounds(margin[0]),
                2=>p.parts.placed(body).bounds(margin[0]),
                _=>unreachable!()
            };
            let (mut lo,mut hi)=(pc_xyz(start.min),pc_xyz(start.max));
            if pc_abi::pc_path_bounds(pc_xyz(travel),pc_xyz(p.bound.min),pc_xyz(p.bound.max),&mut lo,&mut hi).unwrap(){
                paths.push((id,Aabb{min:Vec3::new(lo.x,lo.y,lo.z),max:Vec3::new(hi.x,hi.y,hi.z)}));
            }'''+code[stop:]
    start=code.index('                if bound.min.x > path.max.x')
    stop=code.index('\n            }\n        }',start)
    code=code[:start]+'''
                let q=d.get(other).unwrap();
                let mask=|p:&Proxy|p.collider.map_or((0,0),|v|(v.on,v.touches));
                let (a,b)=mask(p);
                let (c,e)=mask(q);
                match pc_abi::pc_path_pair(pc_xyz(path.min),pc_xyz(path.max),pc_xyz(bound.min),pc_xyz(bound.max),
                    p.body.id==q.body.id,a,b,c,e,p.body.rigid.ccd_mode.into(),q.body.rigid.ccd_mode.into()).unwrap(){
                    0=>(),
                    1=>self.discovered.push(Pair::new(p.id,q.id).unwrap_or_else(|_|unreachable!())),
                    2=>break,
                    _=>unreachable!()
                }'''+code[stop:]
    return code+'\nfn pc_xyz(v:Vec3)->pc_abi::GMV3{pc_abi::GMV3{x:v.x,y:v.y,z:v.z}}\n'

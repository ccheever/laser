// Probe the original private methods in their declaring module.
use super::Words;
impl Words for Axis {
    fn push_words(self,w:&mut Vec<u64>) {
        w.extend(words!(self.arm[0],self.arm[1],self.diag,self.off))
    }
}
struct Endpoint(Body);
impl Words for Endpoint {
    fn push_words(self,w:&mut Vec<u64>) {
        let b=self.0;
        w.extend(words!(b.v,b.spin,b.mass.inv_mass,b.mass.inv_inertia))
    }
}
pub(super) fn probe_rows() {
    let c=PhysicsConfig::default();
    let h=c.dt/c.substeps as f32;
    let p=V::new;
    let mut a=Body::default();
    let mut b=a;
    a.rot=V::X;
    b.rot=V::X;
    b.mass.inv_mass=1.;
    b.mass.inv_inertia=0.5;
    b.v=p(-1.,0.75);
    b.spin=-1.;
    let diag=include!(concat!(env!("S"),"/diag.rs"));
    let k=Axis{diag,off:-1.,..Default::default()};
    for expected in [p(1.,2.),V::X,V::Y,V::ZERO] {
        let slack=p(f32::from(expected.x==0.),f32::from(expected.y==0.));
        let rhs=k.product(expected)-slack;
        case!("product",[k,expected],[k.product(expected)]);
        case!("normal",[diag,k.off,rhs,V::ONE,true,true,false],[k.normal(rhs,V::ONE,[true;2],false)]);
    }
    let k=Axis{diag:V::ONE,off:1.,..Default::default()};
    for enabled in [[true,true],[true,false],[false,true],[false,false]] {
        for joint in [true,false] {
            let x=k.normal(-V::ONE,V::ONE,enabled,joint);
            case!("normal",[k.diag,k.off,-V::ONE,V::ONE,enabled[0],enabled[1],joint],[x]);
        }
    }
    for i in 0..18 {
        if i==17 { b.spin=1.; }
        let mut bodies=[a,b];
        let mut row=Row{ids:[0,1],n:V::X,count:1+i%2,mu:0.4,depth:0.01,
            j:p(1.,0.25),t:p(-0.5,0.25),swept:i%3==0,..Default::default()};
        if (10..14).contains(&i) { row.joint=Some(EntityKey::default().to_entity()); }
        if i%4==0 || i==15 || i==17 { row.coeff=Some(SoftCoeffs::compute(h,4.,1.)); }
        if i==15 || i==17 { row.swept=false; }
        row.anchors[0]=[V::Y,-V::Y];
        row.anchors[1]=[p(-0.02,1.),p(0.001,-1.)];
        if i==2 {row.disc_radius=[0.1,0.2];}
        if i==16 {row.swept=true;row.anchors[1][0].x=0.001;}
        if i==17 {row.anchors[1][0].x=-0.25;}
        row.bucket=-(i as i32);
        row.locator=i;
        row.key.low.index=42;
        row.key.high.index=99;
        row.key.high_subshape=i as u32;
        probe_transitions(row,[a,b],c,h);
        let r=row;
        row.refresh(&bodies,c.slop,true);
        let [[x,y],[z,w]]=r.anchors;
        case!("refresh",[x,y,z,w,vec2(r.disc_radius),a.p,a.rot,b.p,b.rot,r.n,tangent_2d(r.n),1f32,0f32,0.5f32,r.count as u32,r.swept,false,c.slop,true,false,false,false,r.joint.is_some(),r.rest],
            [row.n,row.gap,row.geometric_gap,row.normal,row.tangent,row.touching]);
        let r=row;
        let s=r.coeff.unwrap_or(SoftCoeffs::HARD);
        let relax=i%3==1;
        let count=r.count as u32;
        let joint=r.joint.is_some();
        case!("width",[count,joint],[r.width()]);
        case!("bears_load",[r.swept,joint,count,r.j,r.geometric_gap,r.depth],[r.bears_load()]);
        let mut warm=r;
        let mut pair=[a,b];
        warm.warm(&mut pair);
        case!("warm",[r.n,r.normal,r.tangent,r.mu,r.depth,s.mass_scale,s.impulse_scale,s.bias_rate,r.gap,r.count==2,joint,r.swept,
            r.j,r.t,false,false,Endpoint(a),Endpoint(b),false],
            [warm.j,warm.t,false,false,pair[0].v,pair[0].spin,pair[1].v,pair[1].spin]);
        let mut t=r;
        t.restitution=0.8;
        t.approach=[f32::INFINITY,0.];
        t.responded=[true,true];
        t.capture(&[a,b],h,0.5);
        case!("record_contact",[r.normal,r.n,r.geometric_gap,count,r.swept,t.restitution,h,0.5f32,Endpoint(a),Endpoint(b),
            r.gap,f32::INFINITY,0f32,true,true,false,false],
            [t.gap,vec2(t.approach),t.responded[0],t.responded[1],t.closing_gap[0],t.closing_gap[1]]);
        let mut t=r;
        let mut pair=[a,b];
        t.restitution=0.8;
        t.approach=[-2.,-3.];
        t.responded=[true,true];
        t.bounce(&mut pair,c);
        case!("response",[r.normal,r.n,r.geometric_gap,count,joint,t.restitution,c.restitution_threshold,a.p,b.p,Endpoint(a),Endpoint(b),
            r.gap,-2f32,-3f32,true,true,false,false],
            [pair[0].v,pair[0].spin,pair[1].v,pair[1].spin,vec2(t.approach)]);
        row.solve_inner(&mut bodies,c,h,relax);
        case!("solve",[r.n,r.normal,r.tangent,r.mu,r.depth,s.mass_scale,s.impulse_scale,s.bias_rate,r.gap,r.count==2,r.joint.is_some(),r.swept,
            c.max_push_out_speed,c.restitution_threshold,c.slop,h,relax,r.j,r.t,false,false,Endpoint(a),Endpoint(b),false],
            [row.j,row.t,row.responded[0],row.responded[1],bodies[0].v,bodies[0].spin,bodies[1].v,bodies[1].spin]);
        if !joint {
            for seed in [false,true] {
                let mut pack=lanes::Pack::default();
                let mut aux=lanes::PackAux::default();
                let poses=[a,b].map(|b|BodyPose{p:b.p,rot:b.rot});
                let mut vels=[a,b].map(|b|BodyVel{v:b.v,spin:b.spin});
                let mut rows=[r];
                pack.fill(&mut aux,&rows,&[0],&[a,b],&poses,c.slop);
                if !seed {
                    let mut pad=pack.clone();
                    let mut idle=vels;
                    let mut original=rows;
                    lanes::probe_padding(&mut pad,&mut idle,&c,h,relax);
                    pad.writeback(&aux,&mut original);
                    case!("lane",[r.n,r.normal,r.tangent,r.mu,r.depth,s.mass_scale,s.impulse_scale,s.bias_rate,r.gap,r.count==2,false,r.swept,
                        c.max_push_out_speed,c.restitution_threshold,c.slop,h,relax,r.j,r.t,false,false,Endpoint(a),Endpoint(b),false,false],
                        [original[0].j,original[0].t,false,false,idle[0].v,idle[0].spin,idle[1].v,idle[1].spin]);
                }
                let [x,y]=lanes::probe_lane(&mut pack,&mut vels,&c,h,relax,seed);
                pack.writeback(&aux,&mut rows);
                case!("lane",[r.n,r.normal,r.tangent,r.mu,r.depth,s.mass_scale,s.impulse_scale,s.bias_rate,r.gap,r.count==2,false,r.swept,
                    c.max_push_out_speed,c.restitution_threshold,c.slop,h,relax,r.j,r.t,false,false,Endpoint(a),Endpoint(b),true,seed],
                    [rows[0].j,rows[0].t,x,y,vels[0].v,vels[0].spin,vels[1].v,vels[1].spin]);
            }
        }
        let arm=[p(1.,2.),p(-0.5,2.)];
        let ax=Axis::new(arm,&a,&b);
        case!("axis",[arm[0],arm[1],0f32,1f32,0f32,0.5f32],[ax]);
        case!("speed",[ax,Endpoint(a),Endpoint(b),r.n],[ax.speed(&a,&b,r.n)]);
        let mut pair=[a,b];
        r.apply(&mut pair,r.j,r.t);
        case!("apply",[Endpoint(a),Endpoint(b),r.n,r.normal.arm[0],r.normal.arm[1],r.tangent.arm[0],r.tangent.arm[1],r.j,r.t,false],
            [pair[0].v,pair[0].spin,pair[1].v,pair[1].spin]);
        let gap=[-0.01,0.,f32::EPSILON,f32::EPSILON*2.,1.][i%5];
        let vn=[-2.,-1.,2.][i%3];
        let old=if i%2==0 {f32::INFINITY} else {0.};
        let (mut closing,mut approach,mut responded)=(false,old,true);
        let yes=capture_point_2d(vn,gap,true,h,1.,&mut closing,&mut approach,&mut responded);
        case!("capture",[vn,gap,true,h,1f32,old,true],[closing,approach,responded,yes]);
        let mut va=BodyVel::default();
        let mut vb=BodyVel{v:b.v,spin:b.spin};
        let mass=(i%2) as f32;
        let yes=bounce_point_2d(&a,&b,&mut va,&mut vb,r.n,[0.,1.],mass,0.8,-2.,gap);
        case!("bounce",[a.p,b.p,Endpoint(a),Endpoint(b),r.n,V::Y,mass,0.8f32,-2f32,gap],[yes,va.v,va.spin,vb.v,vb.spin]);
        let mut roll=Roll{arm:i as f32*0.2,spent:0.25};
        let mut pair=[a,b];
        roll.resist(&r,&mut pair);
        case!("resist",[roll.arm,0.25f32,r.j.x,r.j.y,a.spin,b.spin,a.mass.inv_inertia,b.mass.inv_inertia],
            [roll.spent,pair[0].spin,pair[1].spin]);
        case!("wide_bytes",[i as u32,(i+1) as u32],[wide_bytes(i,i+1)]);
    }
}

pub(super) fn probe_limits(){
    probe_row_edges();
    let mut c=PhysicsConfig::default();
    c.max_push_out_speed=1.;
    let h=c.dt/c.substeps as f32;
    let a=Body::default();
    let mut b=a;
    b.mass.inv_mass=1.;
    let axis=Axis{diag:V::ONE,off:0.5,..Default::default()};
    let s=SoftCoeffs{mass_scale:0.5,impulse_scale:0.25,bias_rate:10.};
    let r=Row{ids:[0,1],n:V::X,count:1,normal:axis,tangent:axis,coeff:Some(s),gap:-V::ONE,j:V::ONE,..Default::default()};
    let mut bodies=[a,b];
    let mut row=r;
    row.solve_inner(&mut bodies,c,h,false);
    case!("solve",[r.n,axis,axis,r.mu,r.depth,s.mass_scale,s.impulse_scale,s.bias_rate,r.gap,false,false,false,
        c.max_push_out_speed,c.restitution_threshold,c.slop,h,false,r.j,r.t,false,false,Endpoint(a),Endpoint(b),false],
        [row.j,row.t,row.responded[0],row.responded[1],bodies[0].v,bodies[0].spin,bodies[1].v,bodies[1].spin]);
    probe_limits_extra();
    audit_regressions();
    let mut t=Row{count:2,..r};
    t.capture(&[a,b],h,0.5);
    case!("record_contact",[axis,r.n,r.geometric_gap,2u32,false,t.restitution,h,0.5f32,Endpoint(a),Endpoint(b),
        r.gap,r.approach[0],r.approach[1],false,false,false,false],
        [t.gap,vec2(t.approach),t.responded[0],t.responded[1],t.closing_gap[0],t.closing_gap[1]]);
}

struct Constraint(Row,bool);
impl Words for Constraint {
    fn push_words(self,w:&mut Vec<u64>) {
        let r=self.0;
        let [[x,y],[z,v]]=r.anchors;
        let s=r.coeff.unwrap_or(SoftCoeffs{mass_scale:0.,impulse_scale:0.,bias_rate:0.});
        let k=r.key;
        let e=r.joint.map(EntityKey::from_entity).unwrap_or_default();
        w.extend(words!(r.ids[0] as u32,r.ids[1] as u32,r.bucket as u32,k.low.index,k.low.generation,
            k.high.index,k.high.generation,k.low_subshape,k.high_subshape,r.joint.is_some(),e.index,e.generation,r.locator as u64));
        w.extend(words!(r.n,r.normal,r.tangent,r.mu,r.depth,s.mass_scale,s.impulse_scale,s.bias_rate,
            r.gap,self.1 && r.count==2,self.1 && r.joint.is_some(),r.swept,r.coeff.is_some(),r.count as u32,x,y,z,v,
            vec2(r.disc_radius),r.restitution,r.rest,r.j,r.t,r.responded[0],r.responded[1],
            r.geometric_gap,r.touching,r.closing_gap[0],r.closing_gap[1],vec2(r.approach)));
    }
}
fn probe_transitions(mut r:Row,mut b:[Body;2],c:PhysicsConfig,h:f32) {
    r.approach=[-3.,f32::INFINITY];
    r.responded=[true,true];
    r.restitution=0.8;
    for (op,start,relax) in [(0u32,true,false),(1,false,false),(2,false,false),
                            (3,false,false),(0,false,false),(3,false,true),(4,false,false)] {
        let old=Constraint(r,false);
        let [a,z]=b;
        match op {
            0=>r.refresh(&b,c.slop,start),
            1=>r.capture(&b,h,c.restitution_threshold),
            2=>r.warm(&mut b),
            3=>r.solve_inner(&mut b,c,h,relax),
            4=>r.bounce(&mut b,c),
            _=>unreachable!(),
        }
        case!("update",[op,old,c.max_push_out_speed,c.restitution_threshold,c.slop,h,relax,start,
            a.p,a.rot,Endpoint(a),z.p,z.rot,Endpoint(z)],
            [Constraint(r,true),b[0].v,b[0].spin,b[1].v,b[1].spin]);
    }
}

// Exact equality and the next representable value on both sides of a
// contact. Exercise point two without point one, also with a joint.
fn probe_row_edges() {
    let c=PhysicsConfig::default();
    let h=c.dt/c.substeps as f32;
    let mut a=Body::default();
    a.rot=V::X;
    let mut b=a;
    b.mass.inv_mass=1.;
    b.mass.inv_inertia=0.5;
    b.v=V::new(-2.,0.8);
    let slop=c.slop;
    let epsilon=f32::EPSILON;
    for (i,(x,y)) in [(slop,slop.next_up()),(slop.next_up(),slop),(slop,slop),
        (epsilon,epsilon.next_up()),(epsilon.next_up(),epsilon),(0.,-0.),(-0.,0.),
        (slop.next_up(),slop.next_up())].into_iter().enumerate() {
        let mut r=Row{ids:[0,1],n:V::X,count:2,anchors:[[V::ZERO;2],[V::new(x,1.),V::new(y,-1.)]],
            swept:true,depth:if i==3 || i==4 {slop/2.}else{0.},..Default::default()};
        probe_transitions(r,[a,b],c,h);
        r.swept=false;
        probe_transitions(r,[a,b],c,h);
    }
    for radius in [[0.,0.],[0.,0.5],[0.5,0.],[0.25,0.5]] {
        let x=V::X;
        let y=V::Y;
        let mut r=Row{ids:[0,1],n:x,count:2,anchors:[[x,y],[y,x]],disc_radius:radius,
            joint:Some(EntityKey::default().to_entity()),..Default::default()};
        probe_transitions(r,[a,b],c,h);
        r.joint=None;
        let mut touch=false;
        let (gap,geom,n,t)=row::refresh_contact_axes(r.anchors,radius,a.p,x,b.p,x,x,-y,
            1.,0.,0.5,2,false,false,slop,true,&mut touch,[false;2]);
        case!("refresh",[x,y,y,x,vec2(radius),a.p,x,b.p,x,x,-y,1f32,0f32,0.5f32,2u32,false,false,slop,true,false,false,false,false,0f32],
            [x,gap,geom,n,t,touch]);
    }
    for gap in [0.,h,h.next_down(),h.next_up()] {
        let (mut closing,mut approach,mut responded)=(false,0.,false);
        let yes=capture_point_2d(-1.,gap,true,h,0.5,&mut closing,&mut approach,&mut responded);
        case!("capture",[-1f32,gap,true,h,0.5f32,0f32,false],[closing,approach,responded,yes]);
    }
    let normal=Axis{diag:V::ONE,..Default::default()};
    let tangent=Axis{diag:V::ONE,off:0.75,..Default::default()};
    for count in 0..=2 {
        for (first,second) in [(true,true),(false,true),(true,false)] {
            for rate in [-2.,-c.restitution_threshold,0.] {
                let r=Row{ids:[0,1],n:V::X,count,normal,tangent,restitution:0.8,
                    approach:[rate,-3.],responded:[first,second],..Default::default()};
                let mut pair=[a,b];
                let mut t=r;
                t.bounce(&mut pair,c);
                case!("response",[normal,r.n,r.geometric_gap,count as u32,false,t.restitution,c.restitution_threshold,a.p,b.p,
                    Endpoint(a),Endpoint(b),r.gap,rate,-3f32,first,second,false,false],
                    [pair[0].v,pair[0].spin,pair[1].v,pair[1].spin,vec2(t.approach)]);
                t=r;
                t.capture(&[a,b],h,0.5);
                case!("record_contact",[normal,r.n,r.geometric_gap,count as u32,false,t.restitution,h,0.5f32,Endpoint(a),Endpoint(b),
                    r.gap,rate,-3f32,first,second,false,false],
                    [t.gap,vec2(t.approach),t.responded[0],t.responded[1],t.closing_gap[0],t.closing_gap[1]]);
            }
        }
    }
    for gap in [V::ZERO,V::new(0.,-0.1),V::new(1.,-1.),V::new(-1.,1.),V::new(slop,-1.)] {
        for t in [V::ZERO,V::new(0.5,-0.25),V::new(0.25,0.25)] {
            for vy in [0.3,0.8,1.25,2.75,4.,-4.] {
                b.v=V::new(-2.,vy);
                let mut pair=[a,b];
                let r=Row{ids:[0,1],n:V::X,count:2,normal,tangent,swept:true,gap,mu:0.5,t,
                    j:V::new(2.,0.25),..Default::default()};
                let mut row=r;
                row.solve_inner(&mut pair,c,h,false);
                let s=SoftCoeffs::HARD;
                case!("solve",[r.n,normal,tangent,r.mu,r.depth,s.mass_scale,s.impulse_scale,s.bias_rate,r.gap,true,false,true,
                    c.max_push_out_speed,c.restitution_threshold,c.slop,h,false,r.j,r.t,false,false,Endpoint(a),Endpoint(b),false],
                    [row.j,row.t,row.responded[0],row.responded[1],pair[0].v,pair[0].spin,pair[1].v,pair[1].spin]);
            }
        }
    }
    // An active second impulse makes signed zero on coordinate one observable.
    let soft=SoftCoeffs{mass_scale:1.,impulse_scale:-0.,bias_rate:1.};
    b.v=V::new(-0.,-0.);
    b.spin=-1.;
    for depth in [-0.,0.] {
        let r=Row{ids:[0,1],n:V::X,count:1,normal,tangent,depth,gap:V::new(-0.,0.),
            j:V::new(-0.,1.),coeff:Some(soft),..Default::default()};
        let mut pair=[a,b];
        let mut row=r;
        row.solve_inner(&mut pair,c,h,false);
        case!("solve",[r.n,normal,tangent,r.mu,r.depth,soft.mass_scale,soft.impulse_scale,soft.bias_rate,r.gap,false,false,false,
            c.max_push_out_speed,c.restitution_threshold,c.slop,h,false,r.j,r.t,false,false,Endpoint(a),Endpoint(b),false],
            [row.j,row.t,row.responded[0],row.responded[1],pair[0].v,pair[0].spin,pair[1].v,pair[1].spin]);
    }
}

fn probe_limits_extra(){
    let c=PhysicsConfig::default();
    let h=c.dt/c.substeps as f32;
    let mut a=Body::default();
    a.rot=V::X;
    let mut b=a;
    b.mass.inv_mass=1.;
    for count in 0..=2 {
        for j in [V::ZERO,V::X,V::Y,V::ONE] {
            for gap in [V::ZERO,V::X,V::Y,V::ONE] {
                let r=Row{count,j,swept:true,geometric_gap:gap,..Default::default()};
                case!("bears_load",[true,false,count as u32,j,gap,r.depth],[r.bears_load()]);
            }
        }
    }
    for (count,x,y,swept) in [(1,c.slop.next_up(),0.,true),(2,f32::EPSILON,0.,false)] {
        let mut r=Row{ids:[0,1],n:V::X,count,anchors:[[V::ZERO;2],[V::new(x,1.),V::new(y,-1.)]],
            swept,..Default::default()};
        probe_transitions(r,[a,b],c,h);
        r.joint=Some(EntityKey::default().to_entity());
        r.rest=0.75;
        probe_transitions(r,[a,b],c,h);
    }
    let normal=Axis{diag:V::ONE,..Default::default()};
    for gap in [V::new(0.,c.slop),V::new(0.,c.slop.next_up())] {
        let r=Row{ids:[0,1],n:V::X,count:2,normal,tangent:normal,mu:0.5,swept:true,gap,j:V::ONE,..Default::default()};
        b.v=V::new(0.,2.);
        let mut pair=[a,b];
        let mut row=r;
        row.solve_inner(&mut pair,c,h,false);
        let s=SoftCoeffs::HARD;
        case!("solve",[r.n,normal,normal,r.mu,r.depth,s.mass_scale,s.impulse_scale,s.bias_rate,r.gap,true,false,true,
            c.max_push_out_speed,c.restitution_threshold,c.slop,h,false,r.j,r.t,false,false,Endpoint(a),Endpoint(b),false],
            [row.j,row.t,row.responded[0],row.responded[1],pair[0].v,pair[0].spin,pair[1].v,pair[1].spin]);
    }
    b.v=V::new(-0.,-0.);
    b.spin=-1.;
    let axis=Axis{diag:V::ONE,arm:[V::ZERO,V::new(0.,2.)],..Default::default()};
    let s=SoftCoeffs{mass_scale:1.,impulse_scale:-0.,bias_rate:1.};
    for depth in [-0.,0.]{
        let r=Row{ids:[0,1],n:V::X,count:2,normal:axis,tangent:normal,depth,gap:V::new(-0.,0.),
            j:V::new(-0.,-1.),coeff:Some(s),..Default::default()};
        let mut pair=[a,b];
        let mut row=r;
        row.solve_inner(&mut pair,c,h,false);
        case!("solve",[r.n,axis,normal,r.mu,r.depth,s.mass_scale,s.impulse_scale,s.bias_rate,r.gap,true,false,false,
            c.max_push_out_speed,c.restitution_threshold,c.slop,h,false,r.j,r.t,false,false,Endpoint(a),Endpoint(b),false],
            [row.j,row.t,row.responded[0],row.responded[1],pair[0].v,pair[0].spin,pair[1].v,pair[1].spin]);
    }
}

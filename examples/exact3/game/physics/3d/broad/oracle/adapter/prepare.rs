pub(super) fn prepare_proxy(body:&mut Body,parts:&mut Geometry,child:bool,local:Pose,c:PhysicsConfig)
    ->Result<(f32,Geometry),StepError>{
    let shape=kp::p3_prepare_proxy(&body.loan(),&geometry::k_frame(parts),geometry::k_store(parts),
        child,&body::kp(local),c.dt,c.substeps as u32).unwrap();
    if shape.status==2{
        let bound=match shape.bound{
            1=>SweepBound::Coordinate,2=>SweepBound::SupportCoordinate,
            3=>SweepBound::Rate,4=>SweepBound::SolidRadius,_=>unreachable!()
        };
        return Err(StepError::SweepDomain{body:body.id,bound,value_bits:shape.value});
    }
    body::status(shape.status)?;
    body.radius=shape.radius;
    geometry::publish_proxy_frame(parts,shape.parts);
    let mut placed=parts.clone();
    geometry::publish_proxy_frame(&mut placed,shape.placed);
    Ok((shape.core,placed))
}

fn geo_key(id:EntityKey)->u64{u64::from(id.index)|(u64::from(id.generation)<<32)}
// Only the accepted pose and the working motion columns are borrowed.
fn geo_body(b:&Body)->kg::P3BodyRow{
    let p=b.pose;
    kg::P3BodyRow{
        id:geo_key(b.id),
        pose_t_x:p.translation.x,pose_t_y:p.translation.y,pose_t_z:p.translation.z,
        pose_q_x:p.rotation.x,pose_q_y:p.rotation.y,pose_q_z:p.rotation.z,pose_q_w:p.rotation.w,
        pose_s_x:p.scale.x,pose_s_y:p.scale.y,pose_s_z:p.scale.z,
        rot_x:b.rot.x,rot_y:b.rot.y,rot_z:b.rot.z,rot_w:b.rot.w,
        p_x:b.p.x,p_y:b.p.y,p_z:b.p.z,v_x:b.v.x,v_y:b.v.y,v_z:b.v.z,
        state_rate_x:b.spin.x,state_rate_y:b.spin.y,state_rate_z:b.spin.z,
        ..Default::default()
    }
}
fn geo_child(p:&Proxy)->kg::P3ProxyRow{
    kg::P3ProxyRow{key:geo_key(p.id),root:geo_key(p.body.id),
        present:p.collider.is_some() as _,..Default::default()}
}

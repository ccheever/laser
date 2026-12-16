"""Publish the immutable selector row once, after the producer is admitted."""
def install(src):
    path=src/'renderer.rs'
    old='store.track_poses = crate::rc_native::rc_registration_has(registered.header,2).unwrap();'
    text=path.read_text()
    assert text.count(old)==1
    path.write_text(text.replace(old,'''self.state.register(registered.header,registered.pose_order.is_some());
        store.track_poses = self.state.policy(registered.header,2);'''))

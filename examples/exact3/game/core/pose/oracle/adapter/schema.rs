include!(env!("POSE_ABI"));
use exact_game_core as core_game;
fn main() {
    let list = core_game::list();
    assert_eq!(list.id.0, gc_pose_list_id().unwrap());
    for (i, c) in list.columns.iter().enumerate() {
        let index = u32::try_from(i).unwrap();
        let class = gc_list(index).unwrap();
        assert_eq!(c.id, gc_pose_column_id(index).unwrap());
        assert_eq!(
            class,
            match (c.class, c.writer) {
                (core_game::Class::Saved, core_game::By::Game) => 1,
                (core_game::Class::Saved, core_game::By::Engine) => 2,
                (core_game::Class::Derived, core_game::By::Engine) => 3,
                _ => panic!(),
            }
        );
        let name = [
            "Transform",
            "Links",
            "WorldPose",
            "WorldMatrix",
            "InHierarchy",
        ][i];
        assert_eq!(name, c.short);
        println!("{name} {class}");
    }
    assert_eq!(gc_list(5).unwrap(), 0);
    assert_eq!(gc_pose_column_id(5).unwrap(), 0);
}

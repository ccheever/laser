include!(env!("POSE_ABI"));
use exact_game_core as core_game;
fn main() {
    use core_game::{
        data::{Data, SavedField, Shape},
        Transform, WorldPose,
    };
    let mut wire = String::new();
    for (name, world, shape, inline) in [
        ("Transform", false, Transform::shape(), Transform::INLINE),
        ("WorldPose", true, WorldPose::shape(), WorldPose::INLINE),
    ] {
        let Shape::Record(r) = shape else {
            unreachable!()
        };
        let desc = gc_pose_descriptor(world).unwrap();
        assert_eq!(desc.id, r.id);
        assert_eq!(usize::try_from(desc.fields).unwrap(), r.fields.len());
        let [field] = r.fields.as_slice() else {
            unreachable!()
        };
        let Shape::Record(child) = &field.shape else {
            unreachable!()
        };
        assert_eq!(desc.child, child.id);
        assert_eq!(desc.tag, field.tag);
        assert!(desc.positional && !desc.defaulted && field.default.is_none());
        assert_eq!(desc.inline_value, inline);
        if world {
            wire.push_str("#[cfg(debug_assertions)]\n");
        }
        wire.push_str(&format!(
            "wire!({name}, {world}, {}, {});\n",
            desc.tag, desc.inline_value
        ));
    }
    std::fs::write("wire.rs", wire).unwrap();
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

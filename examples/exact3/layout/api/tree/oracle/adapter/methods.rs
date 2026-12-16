// Arm a fresh expectation around one Rust method at a time. A call to a
// different K function (e.g. validation) cannot satisfy a read projection.
use exact_layout::*;

macro_rules! enter {
    ($name:ident,$entry:ident,$call:expr) => {{
        tree_k::WITNESS.set(Some((stringify!($name),stringify!($entry))));
        let _=std::hint::black_box($call);
        assert!(tree_k::WITNESS.take().is_none(),"missing K entry for {}",stringify!($name));
        println!("{}",stringify!($name));
    }};
}
fn main() {
    let mut t=SimpleTree::default();
    enter!(insert,la_tree_page_insert,t.insert(None,BoxStyle::default()));
    let doomed=t.insert(None,BoxStyle::default());
    enter!(remove,la_tree_page_take,t.remove(doomed));
    let r=t.insert(None,BoxStyle::default());
    let a=t.insert(Some(r),BoxStyle::default());
    t.set_text(a,"item".into());
    enter!(begin_turn,la_tree_mutations_begin_turn,TreeMutations::begin_turn(&mut t));
    enter!(turn,la_tree_mutations_turn,TreeMutations::turn(&t));
    enter!(touch_local,la_tree_mutations_touch_local,TreeMutations::touch_local(&mut t,a));
    enter!(removed_nodes,la_tree_mutations_removed_nodes,TreeMutations::removed_nodes(&mut t));
    enter!(has_unread_keywords,la_tree_project_node,LayoutTree::has_unread_keywords(&t,r));
    enter!(contains,la_tree_project_live,LayoutTree::contains(&t,r));
    enter!(check_subtree,la_tree_check_request,LayoutTree::check_subtree(&t,r));
    enter!(has_leaf_storage,la_tree_project_info,LayoutTree::has_leaf_storage(&t));
    enter!(leaf_source,la_tree_project_node,LayoutTree::leaf_source(&t,a));
    enter!(mutations,la_tree_project_info,LayoutTree::mutations(&mut t));
    enter!(has_measured_leaf,la_tree_project_node,LayoutTree::has_measured_leaf(&t,a));
    enter!(children,la_tree_project_node,LayoutTree::children(&t,r));
    enter!(parent,la_tree_project_node,LayoutTree::parent(&t,a));
    enter!(style,la_tree_project_node,LayoutTree::style(&t,a));
    enter!(anonymous_style,la_tree_anonymous_fields,LayoutTree::style(&t,a.anonymous_text()));
    enter!(text_style,la_tree_project_node,LayoutTree::text_style(&t,a));
    enter!(paragraph_limit,la_tree_project_node,LayoutTree::paragraph_limit(&t,a));
    enter!(text,la_tree_project_node,LayoutTree::text(&t,a));
    enter!(text_source,la_tree_project_node,LayoutTree::text_source(&t,a));
    enter!(epoch,la_tree_project_node,LayoutTree::epoch(&t,a));
    enter!(style_epoch,la_tree_project_node,LayoutTree::style_epoch(&t,a));
    enter!(natural_gen,la_tree_project_info,LayoutTree::natural_gen(&t));
    enter!(deps,la_tree_project_node,LayoutTree::deps(&t,a));
    enter!(hints,la_tree_project_node,LayoutTree::hints(&t,a));
    enter!(calc_table,la_tree_project_info,LayoutTree::calc_table(&t));
    enter!(node_info,la_tree_project_node,LayoutTree::node_info(&t,a));
    enter!(child_index,la_tree_project_index,t.child_index(a));
    enter!(state_text,la_tree_state_step,t.state_text(&mut String::new()));
    enter!(layout_refusal,la_tree_project_admission,BoxStyle::default().layout_refusal("x",&TextStyle::default()));
    let b=t.insert(None,BoxStyle::default());
    enter!(insert_at,la_tree_project_siblings,t.reparent(b,r,0));
    enter!(move_at,la_tree_project_siblings,t.reparent(b,r,1));
    enter!(detach_at,la_tree_project_siblings,t.remove(b));
    enter!(retire_slot,la_tree_close_action,LayoutTree::retire_slot(&mut t));
}

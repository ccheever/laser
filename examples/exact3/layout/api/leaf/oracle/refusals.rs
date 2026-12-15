// Compile the same private boundary checks into the reference and the adapter.
#[cfg(test)]
mod leaf_boundaries {
    use super::*;

    #[test]
    #[should_panic(expected = "measured leaf requires a live node")]
    fn dead_before_same_absence() {
        let mut tree = SimpleTree::default();
        let _ = tree.set_measured_leaf(NodeKey::default(), Epoch(7), None);
    }

    #[test]
    #[should_panic(expected = "measured leaf requires a live node")]
    fn dead_before_local_replacement() {
        let mut tree = SimpleTree::default();
        tree.replace_measured_leaf_local(NodeKey::default(), None);
    }

    #[cfg(debug_assertions)]
    #[test]
    fn identity_query_without_an_epoch() {
        let tree = SimpleTree::default();
        assert!(tree.has_source(NodeKey::default(), None));
        let source: Source = Rc::new(LeafMetrics::fixed([U::from_raw(1); 2]));
        assert!(!tree.has_source(NodeKey::default(), Some(&source)));
    }

    #[test]
    #[should_panic(expected = "saved measured leaf")]
    fn restore_empty() {
        MeasuredLeaves::default().restore(NodeKey::default(), true);
    }

    #[test]
    fn clear_saved_full_width() {
        for keep in [0, 3, 4, 5, u32::MAX as usize, 1usize << 32, usize::MAX] {
            let mut table = MeasuredLeaves::default();
            let node = NodeKey {
                index: 1,
                generation: 1,
            };
            let source: Source = Rc::new(LeafMetrics::fixed([U::from_raw(1); 2]));
            table.set(node, Some(Some(source.clone())));
            assert!(table.save(node));
            assert_eq!(Rc::strong_count(&source), 3);
            table.clear_saved(keep);
            assert_eq!(Rc::strong_count(&source), 2);
            assert!(!table.retire_saved());
            assert!(table.save(node));
            assert!(table.retire_saved());
            table.clear_saved(keep);
        }
    }

    #[test]
    fn sizing_tags_and_repeat_cache_hit() {
        assert!(
            LeafSizing::Replaced {
                ratio_from_host: false
            }
            .is_replaced()
        );
        assert!(!LeafSizing::Button.is_replaced());
        let mut tree = SimpleTree::default();
        let node = tree.insert(None, BoxStyle::default());
        let u = U::from_raw;
        let mut source = LeafMetrics::fixed([u(19), u(7)]);
        source.contributions[0].min_content = u(3);
        let mut cache = Pages::default();
        for _ in 0..2 {
            assert_eq!(
                measure_leaf_cached(&tree, node, &source, EnvRevision(1), [None; 2], &mut cache),
                Some((u(3), u(19), u(7), None)),
            );
        }
    }

    fn step(complex: bool, posted: bool) -> FrameStep {
        let mut tree = SimpleTree::default();
        let mut style = BoxStyle::default();
        if complex {
            style.aspect_ratio = Some(AspectRatio::new(1., 2.));
        }
        let node = tree.insert(None, style);
        let arena = FragmentArena::default();
        let mut ctx = StepContext {
            tree: &tree,
            node,
            arena: &arena,
            key: None,
            prior: None,
            child: None,
            child_proof: None,
            provisional: None,
            shaping: &[],
            inline_cache: None,
        };
        let source = posted.then(|| Rc::new(LeafMetrics::fixed([U::from_raw(3); 2])) as Source);
        let question = QuestionKind::Layout(ConstraintSpace::default());
        frame(&question, source).step(&mut ctx, &mut Budget::new(1))
    }

    #[test]
    fn unavailable_before_missing_key() {
        assert!(matches!(
            step(true, false),
            FrameStep::Refuse(LayoutRefusal::Leaf(LeafFailure::Unavailable))
        ));
    }

    #[test]
    #[should_panic(expected = "called `Option::unwrap()` on a `None` value")]
    fn missing_key() {
        let _ = step(false, true);
    }

    #[test]
    #[should_panic(expected = "called `Option::unwrap()` on a `None` value")]
    fn missing_key_after_ratio() {
        let _ = step(true, true);
    }
}

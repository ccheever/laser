mod tree;
use exact_layout::*;

fn main() {
    tree::tree();
    tree::rollback();
    tree::state();
    tree::state_values();
    tree::admission();
    order();
    children();
    // Suspended prefix from style/tests.rs, plus both sides of each part boundary.
    for rule in [WhiteSpace::Normal, WhiteSpace::Nowrap, WhiteSpace::Pre,
                 WhiteSpace::PreWrap, WhiteSpace::PreLine, WhiteSpace::BreakSpaces] {
        let mut tree = SimpleTree::default();
        let k = tree.insert(None, BoxStyle::default());
        tree.set_text_style(k, TextStyle {white_space:rule, ..Default::default()});
        let mut cases: Vec<(usize, u8)> = vec![(0,32),(1,9),(1,10),(1,11),(1,12),(1,13),(1,32),(1,120)];
        if rule == WhiteSpace::Normal {
            cases.extend([(16383,32),(16384,10),(16385,32),(16385,120),(32769,120)]);
            let mut rng = 1248u32;
            for _ in 0..32 {
                rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
                cases.push(((rng%97+1) as usize, (rng>>25) as u8));
            }
        }
        for (n, byte) in cases {
            let mut text = vec![32;n];
            if n>0 { text[n-1]=byte; }
            tree.set_text(k,String::from_utf8(text).unwrap());
            println!("{} {n} {byte} {}", rule as u32, rendered_text(&tree,k) as u32);
        }
    }
}

fn children() {
    let mut t = SimpleTree::default();
    let root=t.insert(None,BoxStyle::default());
    t.set_text(root," ".repeat(16384)+"x");
    let group=t.insert(Some(root),BoxStyle {display:Display::Contents,..Default::default()});
    t.set_text(group,"child".into());
    t.insert(Some(group),BoxStyle {display:Display::None,..Default::default()});
    t.insert(Some(group),BoxStyle::default());
    t.insert(Some(root),BoxStyle::default());
    for mut c in [BoxChildren::new(root), BoxChildren::measured(root)] {
        print!("children {}",c.has_raw_text(&t,root) as u32);
        c=c.restarted(root);
        while let Some(step)=c.step(&t) {
            if let Some(k)=step {print!(" {}:{}",k.index,k.generation)} else {print!(" -")}
        }
        println!();
    }
    for change in 0..5 {
        let mut a=SimpleTree::default();
        let k=a.insert(None,BoxStyle::default());
        a.set_text(k," ".repeat(16385));
        let mut scan=TextScan::default();
        assert_eq!(scan.step(&a,k),None);
        if change==1 || change==2 || change==3 { a=SimpleTree::default(); a.insert(None,BoxStyle::default()); }
        if change<4 {
            a.set_text(k,if change==2 {"x".into()} else {"x".to_string()+&" ".repeat(16384)});
        }
        println!("scan {change} {}",scan.step(&a,k).unwrap() as u32);
    }
}

fn order() {
    for n in [16,64,65,128,129,257,8192,65536] {
        let mut t=SimpleTree::default();
        let root=t.insert(None,BoxStyle::default());
        let keys:Vec<_>=(0..n).map(|i| {
            let mut s=BoxStyle::default();
            if i%3==0 {s.writing.mode=WritingMode::SidewaysRl}
            t.insert(Some(root),s)
        }).collect();
        t.reparent(keys[1],root,2);
        t.reparent(keys[n-1],root,0);
        t.reparent(keys[3],root,n-1);
        t.remove_one_local(keys[0],&mut vec![]);
        let child=t.insert(None,BoxStyle::default()); t.reparent(child,root,n-2);
        let mut digest=1u64;
        for &key in t.children(root) {
            for word in [key.index,key.generation,u32::try_from(t.child_index(key).unwrap()).unwrap(),t.check_subtree(key).is_err() as u32] {
                digest=digest.wrapping_mul(65599).wrapping_add(word as u64);
            }
        }
        println!("order {n} {digest}");
    }
}

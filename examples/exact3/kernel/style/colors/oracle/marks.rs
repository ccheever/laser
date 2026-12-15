static COLOURED: LazyLock<Vec<StyleId>> = LazyLock::new(|| {
    StyleId::ALL
        .into_iter()
        .filter(|id| laser_style::ks_style_coloured(id.codec() as u32).unwrap())
        .collect()
});

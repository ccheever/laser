// Slot types are those of the existing engine and origin-start providers.
// Both start entries use this dispatcher and the same effect slots.
fn launch(
    selection: Option<CollectionLinks>,
    envelope: Vec<u8>,
    path: PathBuf,
    session: u64,
    platform: Box<dyn StyledPlatform>,
    viewport: Viewport,
    silent: Duration,
    wake: Box<dyn Fn() + Send + Sync>,
    registry: impl FnOnce() -> Product,
    #[cfg(feature = "startup-probe")] probe: std::sync::Arc<probe::Probe>,
) -> Result<Starting<OriginEngine>, StartRefused> {
    let flags = k::ao_entry(selection.is_some(), cfg!(feature = "startup-probe")).unwrap();
    #[cfg(feature = "startup-probe")]
    if flags & 1 != 0 {
        probe.begin()
    }
    let (action, plan, product, partition) = admission(&envelope, &path, registry, selection)?;
    let row_pairs = product.links.row_pairs;
    let directory = move || {
        let native = NativeDirectory::new(partition, Default::default());
        #[cfg(feature = "startup-probe")]
        let native = probe::MeasuredDirectory(native, probe);
        Directory(native)
    };
    let open = move |launched, selected| {
        open_styled(selected, session, platform, viewport, launched, row_pairs)
    };
    match action {
        7 => exact_origin_start::start_admitted(
            plan.unwrap(),
            product.product_links,
            path,
            directory,
            descriptor,
            silent,
            wake,
            open,
        ),
        #[cfg(test)]
        8 => {
            let read = match flags & 2 {
                2 => CollectionPlan::decode,
                _ => unreachable!(),
            };
            let writer = match flags & 4 {
                4 => ProjectedOrigin::LINKS,
                _ => unreachable!(),
            };
            exact_origin_start::start_reading(
                read,
                |_| ProductLinks {
                    collection: selection.unwrap(),
                    writer,
                },
                &envelope,
                path,
                directory,
                descriptor,
                silent,
                wake,
                open,
            )
        }
        _ => unreachable!(),
    }
}

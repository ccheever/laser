            let widest = k::rc_layer_widest(a.format as u32, gpu.bound, whole).unwrap();
            for mip in 0..if MIPS { a.levels } else { 1 } {
                let [width, height] = if MIPS { a.mip(mip).0 } else { a.size };
                let used = gpu.writes.len().try_into().unwrap();
                let fill = |rows: &mut [LayerWrite]| {
                    k::rc_assets_rebuild(rows, used, rows.len().try_into().unwrap(), u32::try_from(slot).unwrap(), u32::try_from(array).unwrap(), mip,
                                         width, height, a.layers, widest).unwrap()
                };
                let needed: u32 = fill(&mut gpu.writes).try_into().expect("layer queue capacity");
                gpu.writes.resize(needed as usize, LayerWrite::default());
                assert_eq!(fill(&mut gpu.writes), u64::from(needed));
            }
        }
    }
}


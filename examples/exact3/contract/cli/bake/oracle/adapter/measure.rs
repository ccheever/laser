        Ok(measured(&crate::measure_loan::pack(
            known,
            m.width,
            m.height,
            false,
            Some((
                [min_m.width, min_m.height, max_m.width, max_m.height],
                m.first_baseline,
            )),
        )))
    }
}

struct FixedLeaf {
    width: f32,
    height: f32,
    has_ratio: bool,
}
impl MeasureLeaf for FixedLeaf {
    fn measure(&self, known: [Option<LayoutUnit>; 2]) -> Result<LeafMetrics, LeafFailure> {
        Ok(measured(&crate::measure_loan::pack(
            known,
            self.width,
            self.height,
            self.has_ratio,
            None,
        )))
    }
}
fn measured(s: &[u8]) -> LeafMetrics {
    let mut d = [0; 44];
    assert_eq!(cli_k::cli_layout_measure(s, &mut d).unwrap(), 44);
    let at = |i: usize| LayoutUnit::from_raw(i32::from_le_bytes(d[i..i + 4].try_into().unwrap()));
    LeafMetrics {
        size: [at(0), at(4)],
        has_natural_size: true,
        contributions: [
            MinMaxSizes {
                min_content: at(8),
                max_content: at(12),
            },
            MinMaxSizes {
                min_content: at(16),
                max_content: at(20),
            },
        ],
        baseline: (d[24] != 0).then(|| at(28)),
        ratio: (d[32] != 0).then(|| f64::from_le_bytes(d[36..44].try_into().unwrap())),
    }
}


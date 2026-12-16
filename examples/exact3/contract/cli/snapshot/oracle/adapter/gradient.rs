fn snapshot_stops(g:&Gradient)->(Vec<u8>,Vec<u32>) {
    g.stops.iter().map(|s|(match s.unit {
        StopUnit::Percent=>0,StopUnit::Px=>1,StopUnit::Auto=>2,
    },s.at.to_bits())).unzip()
}

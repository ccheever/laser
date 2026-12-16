#[cfg(test)]
mod audit_probe {
    use super::*;
    #[test]
    fn report_rows() {
        let rows: Vec<_>=copies::cells().into_iter().enumerate().map(|(i,cell)|
            copy_time(&cell,&copies::Times{tick:i as f64*1e6,hash:0.,restore:0.,journal:0.,journal_bytes:0})
        ).collect();
        assert_eq!(baseline(&rows[..1],&rows[1]),0.);
        let r=summary(&rows,&[],SIZES[1]);
        assert_eq!(r.clustered,1.);
        assert!(r.every.is_nan());
        assert_eq!(verdict(r.wide,1.),"1.00 against 1 (met)");
    }
}

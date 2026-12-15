#![allow(dead_code)]
include!(env!("STORE_OWNER"));

fn main() {
    let mut s = host::Session::new(2).unwrap();
    for (i, row) in include_str!("vectors.csv").lines().enumerate() {
        let fields: Vec<u32> = row.split(',').map(|v| v.parse().unwrap()).collect();
        let [_, size, page, id, live, probe, got, was]: [u32; 8] = fields.try_into().unwrap();
        if i % 65 == 0 {
            if i != 0 { s.destroy(0).unwrap(); }
            s.create(0).unwrap();
            assert_eq!(s.gs_len(0).unwrap(), 0);
        }
        if i % 5 == 0 {
            assert_eq!(s.gs_at(0, page).unwrap(), was);
            assert!(s.gs_resize(0, size).unwrap());
            assert!(s.gs_put(0, page, id).unwrap());
            let mut snapshot = vec![0; size as usize];
            assert!(s.gs_export(0, &mut snapshot).unwrap());
            s.create(1).unwrap();
            assert!(s.gs_install(1, &snapshot).unwrap());
            assert!(!s.gs_install(1, &snapshot).unwrap());
            assert_eq!(s.gs_at(1, page).unwrap(), id);
            assert!(s.gs_put(0, page, 50_000).unwrap());
            assert_eq!(s.gs_at(1, page).unwrap(), id);
            assert!(s.gs_put(0, page, id).unwrap());
            s.destroy(1).unwrap();
        }
        assert_eq!(s.gs_len(0).unwrap(), size);
        assert_eq!(s.gs_present(0).unwrap(), live);
        assert_eq!(s.gs_at(0, probe).unwrap(), got);
    }
}

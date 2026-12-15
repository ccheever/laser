use crate::Refused;
use crate::{k, result};
impl AssetBundle {
    pub fn encode(&self) -> Result<Vec<u8>, Refused> {
        let mut bytes = vec![];
        let mut cursor = [0; 2];
        let mut add = |key: u64, src: &[u8], table: &mut Vec<u64>| -> Result<(), Refused> {
            crate::count(src.len())?;
            let mut desc = [0; 3];
            loop {
                let code = k::ga_store(key, src, &mut bytes, &mut desc, &mut cursor).unwrap();
                if code != 838 {
                    result(code)?;
                    table.extend(desc);
                    return Ok(());
                }
                bytes.resize(cursor[1] as usize, 0);
            }
        };
        let (mut families, mut records) = (vec![], vec![]);
        for f in &self.families {
            add(f.encoding as _, &f.catalogue, &mut families)?;
        }
        for (key, b) in &self.records {
            add(*key, b, &mut records)?;
        }
        let mut dst = vec![];
        let mut order = vec![0; self.records.len() + 1];
        let mut need = [0];
        loop {
            let code =
                k::ga_encode_bundle(&bytes, &families, &records, &mut order, &mut dst, &mut need)
                    .unwrap();
            if code != 838 {
                result(code)?;
                return Ok(dst);
            }
            dst.resize(need[0] as usize, 0);
        }
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, Refused> {
        crate::count(bytes.len())?;
        let mut f = [0; 12];
        let mut r = vec![];
        let mut count = [0; 2];
        loop {
            let status = k::ga_bundle(bytes, &mut f, &mut r, &mut count).unwrap();
            if status != 838 {
                result(status)?;
                break;
            }
            r.resize(count[1] as usize * 3, 0);
        }
        let own = |d: &[u64]| {
            let mut value = vec![0; usize::try_from(d[2]).unwrap()];
            assert_eq!(k::ga_extract(bytes, d, &mut value).unwrap(), 0);
            value
        };
        Ok(Self {
            families: f
                .chunks_exact(3)
                .take(count[0] as usize)
                .map(|d| AssetFamily {
                    encoding: Encoding::from_byte(d[0] as _).unwrap(),
                    catalogue: own(d),
                })
                .collect(),
            records: r.chunks_exact(3).map(|d| (d[0], own(d))).collect(),
        })
    }
    fn family(&self, caps: u32, tag: u32) -> Option<&AssetFamily> {
        let tags = self
            .families
            .iter()
            .map(|f| f.encoding as u8)
            .collect::<Vec<_>>();
        self.families
            .get(k::ga_select(&tags, caps, tag).unwrap() as usize)
    }
    pub fn select(&self, caps: Capabilities) -> Option<&AssetFamily> {
        self.family(caps.0, 4)
    }
    pub fn records_for(&self, f: &AssetFamily) -> Result<Vec<(u64, Vec<u8>)>, Refused> {
        let mut n = [0];
        let ids = self.records.iter().map(|r| r.0).collect::<Vec<_>>();
        let mut keys = vec![];
        let mut slots = vec![];
        loop {
            let code =
                k::ga_records_for(&f.catalogue, &ids, &mut keys, &mut slots, &mut n).unwrap();
            if code != 838 {
                result(code)?;
                break;
            }
            keys.resize(n[0] as _, 0);
            slots.resize(n[0] as _, 0);
        }
        Ok(slots
            .into_iter()
            .take(n[0] as usize)
            .map(|i| self.records[i as usize].clone())
            .collect())
    }
    pub fn family_metrics(&self, enc: Encoding) -> Option<FamilyMetrics> {
        let mut m = [0; 6];
        result(k::ga_metrics(&self.family(0, enc as _)?.catalogue, &mut m).unwrap()).ok()?;
        let [catalogue_bytes, model_bytes, model_picture_bytes, other_bytes, total_bytes, gpu_texture_bytes] =
            m.map(|x| x as usize);
        Some(FamilyMetrics {
            catalogue_bytes,
            model_bytes,
            model_picture_bytes,
            other_bytes,
            total_bytes,
            gpu_texture_bytes,
        })
    }
}

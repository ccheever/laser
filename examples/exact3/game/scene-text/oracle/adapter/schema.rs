        #[cfg(debug_assertions)]
        let unchecked = self.seed.shape_unchecked;
        #[cfg(not(debug_assertions))]
        let unchecked = false;
        let mut count=[self.schema_bytes];
        let status=st_k::st_bake_charge(bytes,self.seed.schema_held,unchecked,&mut count).unwrap();
        if status==1 {
            return Err(format!(
                "the bundle's schemas exceed {} bytes; write shallower or smaller records",
                self.seed.schema_held
            ));
        }
        if status==2 {
            let total=self.schema_bytes+bytes;
            return Err(format!(
                "the bundle's schemas would hold {total} bytes, past {}, the ceiling of a bundle; write shallower or smaller records",
                self.seed.schema_held
            ));
        }
        let total=count[0];

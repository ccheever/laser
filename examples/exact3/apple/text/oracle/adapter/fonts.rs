    use crate::fonts_k::host::Session;
    use exact_text_coretext::ffi::CtFont;
    use std::sync::{Arc, Mutex};

    struct Held(Session);
    // SAFETY: the private K arena has no thread-local references. All state
    // access is exclusive. Only retained immutable CTFont handles travel.
    unsafe impl Send for Held {}
    struct Catalogue(Mutex<Held>);

    impl Default for Catalogue {
        fn default() -> Self {
            let mut table=Session::new(1).unwrap();
            table.create(0).unwrap();
            Self(Mutex::new(Held(table)))
        }
    }
    impl Catalogue {
        fn add(&mut self, face:u32, size:u32, font:CtFont) {
            // SAFETY: transfer this retain to the accepted row until Drop.
            let ptr=unsafe {font.as_ptr()};
            assert!(self.0.get_mut().unwrap().0.font_add(0,face,size,ptr as u64).unwrap());
            core::mem::forget(font);
        }
    }
    impl Clone for Catalogue {
        fn clone(&self) -> Self {
            let mut copy=Self::default();
            let mut src=self.0.lock().unwrap();
            let mut key=[0;2];
            for i in 0..u32::MAX {
                let handle=src.0.font_read(0,i,&mut key).unwrap();
                if handle==0 {break;}
                // SAFETY: src owns this reference during the retain.
                let font=unsafe {CtFont::borrow(handle as *const c_void)}.unwrap();
                copy.add(key[0],key[1],CtFont::clone(&font));
            }
            copy
        }
    }
    impl Drop for Catalogue {
        fn drop(&mut self) {
            let table=self.0.get_mut().unwrap_or_else(|e| e.into_inner());
            loop {
                let handle=table.0.font_pop(0).unwrap();
                if handle==0 {break;}
                // SAFETY: pop removes the unique retain for this row.
                drop(unsafe {CtFont::own(handle as *const c_void)}.unwrap());
            }
        }
    }

    #[derive(Clone, Default)]
    pub struct DrawFonts(Arc<Catalogue>);


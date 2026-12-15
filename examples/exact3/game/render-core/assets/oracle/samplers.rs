use crate::producer::Registrar;
use crate::rc_native as k;
use exact_gpu_device::{AddressMode, Compare, Filter, SamplerDesc};
impl Registrar<'_> {
    pub fn sampler(&mut self, binding: u32, filter: Filter) {
        self.submit_sampler(
            0,
            binding,
            filter,
            AddressMode::ClampToEdge,
            Filter::Nearest,
            1,
        );
    }
    pub fn sampler_address(
        &mut self,
        binding: u32,
        filter: Filter,
        address: AddressMode,
        mipmap: Filter,
    ) {
        self.submit_sampler(1, binding, filter, address, mipmap, 1);
    }
    pub fn sampler_anisotropic(
        &mut self,
        binding: u32,
        filter: Filter,
        address: AddressMode,
        mipmap: Filter,
        anisotropy: u8,
    ) {
        self.submit_sampler(2, binding, filter, address, mipmap, anisotropy);
    }
    pub fn comparison_sampler(&mut self, binding: u32, filter: Filter) {
        self.submit_sampler(
            3,
            binding,
            filter,
            AddressMode::ClampToEdge,
            Filter::Nearest,
            1,
        );
    }
    fn submit_sampler(
        &mut self,
        kind: u32,
        binding: u32,
        filter: Filter,
        address: AddressMode,
        mipmap: Filter,
        anisotropy: u8,
    ) {
        let word = k::rc_sampler(
            kind,
            binding,
            filter as u32,
            address as u32,
            mipmap as u32,
            anisotropy.into(),
        )
        .unwrap();
        match word as u8 {
            0 => {}
            4 => panic!("sampler anisotropy must be in 1..=16, got {anisotropy}"),
            5 => panic!("anisotropic sampler requires linear min/mag and mipmap filters"),
            _ => unreachable!(),
        }
        let address = match word >> 8 & 3 {
            0 => AddressMode::ClampToEdge,
            1 => AddressMode::Repeat,
            2 => AddressMode::MirrorRepeat,
            _ => unreachable!(),
        };
        let f = |bit: u32| {
            if word >> bit & 1 == 1 {
                Filter::Linear
            } else {
                Filter::Nearest
            }
        };
        let compare = (word >> 12 & 1 == 1).then_some(Compare::GreaterEqual);
        self.registered.samplers.push((
            (word >> 32) as u32,
            SamplerDesc {
                address,
                min: f(10),
                mag: f(10),
                mipmap: f(11),
                compare,
            },
            (word >> 16) as u8,
        ));
    }
}

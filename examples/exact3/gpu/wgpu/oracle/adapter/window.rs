// Projections of the three negotiated formats, two color spaces and modes.
impl Setup {
    fn row(self, color: WindowColor) -> k::WgWindowRow {
        use wgpu::TextureFormat as F;
        k::WgWindowRow {
            format: match self.format {
                F::Bgra8Unorm => 0,
                F::Rgba8Unorm => 1,
                F::Rgba16Float => 2,
                _ => unreachable!(),
            },
            space: (self.color_space == wgpu::SurfaceColorSpace::ExtendedSrgbLinear) as u32,
            mode: (self.mode == wgpu::PresentMode::Mailbox) as u32,
            usage: self.usage.bits(),
            latency: self.latency,
            color: (color == WindowColor::Hdr) as u32,
        }
    }

    fn project(row: k::WgWindowRow) -> Self {
        use wgpu::{PresentMode as P, SurfaceColorSpace as C, TextureFormat as F};
        Self {
            format: [F::Bgra8Unorm, F::Rgba8Unorm, F::Rgba16Float][row.format as usize],
            color_space: [C::Auto, C::ExtendedSrgbLinear][row.space as usize],
            mode: [P::Fifo, P::Mailbox][row.mode as usize],
            usage: wgpu::TextureUsages::from_bits_retain(row.usage),
            latency: row.latency,
        }
    }
}

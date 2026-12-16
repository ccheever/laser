            let screen = matches!(pass.camera, PassCamera::Screen);
            let pixel = self.pixel.as_ref().filter(|_| facts.pixel.is_some());
            let raster = pass.post.is_none() && !screen
                && pixel.is_some_and(|p| p.raster(passes, n, math.matrix()));
            let globals_size = match k::rc_frame_dimensions(pass.post.is_some(), screen,
                pixel.is_some(), raster, matches!(pass.target, PassTarget::View),
                matches!(pass.name, "post.scene" | "post.depth")).unwrap() {
                0 => size,
                1 => facts.pixels,
                2 => math.virtual_size(),
                _ => unreachable!(),
            };

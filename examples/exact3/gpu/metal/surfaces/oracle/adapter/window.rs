    pub fn attach_window(&mut self, surface: SurfaceId, window: &WindowLayer,
                         [width,height]: [u32;2], visible: bool) -> Result<Pacing,String> {
        let mut answer = None;
        surface::drive(20,0,0,|op| {
            match op {
                20 => self.convert_presents()?,
                21 => self.check_extent(width,height,false)?,
                22 => self.attach_view(surface,&window.host,[width,height],visible)?,
                23 => {
                    let s=self.layers.get_mut(&surface).unwrap();
                    s.window_size=Some(WindowSize::request(&s.layer,[width,height])?);
                }
                24 => answer=Some(self.pace_metal_layer(surface,None)?),
                25 => {
                    answer=self.metal_pacing(surface);
                    return Ok(matches!(answer,Some(Pacing::NextDrawable(_))) as u64)
                }
                26 => self.detach_surface(surface),
                _ => unreachable!()
            }
            Ok(0)
        })?;
        Ok(answer.unwrap())
    }

    pub fn acquire_drawable(&mut self,surface: SurfaceId,timeout: Duration) -> Result<bool,String> {
        let tag=match self.metal_pacing(surface).ok_or("Metal layer is not attached")? {
            Pacing::DisplayLink=>0, Pacing::NextDrawable(_)=>1,
            Pacing::Stopping(_)=>2, Pacing::Undetached=>3,
        };
        #[cfg(all(test, any(target_os = "macos", target_env = "sim"), debug_assertions))]
        let settles = self.seed != crate::tests::Seed::LeavesStopping;
        #[cfg(not(all(test, any(target_os = "macos", target_env = "sim"), debug_assertions)))]
        let settles = true;
        let mut drawable = None;
        let mut held = false;
        surface::drive(30, tag, settles as u64, |op| {
            match op {
                30 => {
                    self.layers[&surface].check_size()?;
                    return Ok(self.layers[&surface].visible() as u64)
                }
                31 => held=self.next_display_update(surface,timeout)?.is_some(),
                32 => self.layers.get_mut(&surface).unwrap().settle()?,
                33 => {
                    drawable=ffi::native("acquire the layer's drawable",||self.layers[&surface].layer.next_drawable())?;
                    held=drawable.is_some();
                }
                34 => self.supply_next_drawable(surface,drawable.take())?,
                _ => unreachable!()
            }
            Ok(0)
        })?;
        Ok(held)
    }

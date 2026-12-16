    fn check(&self, clips: &[k::GcxNamed]) -> Result<(), ClipError> {
        let points: Vec<_> = self.points.iter().map(|p|
            k::GcxPoint { clip: p.clip.0, x: p.at[0], y: p.at[1] }
        ).collect();
        let r = k::gcx_admit(&points,self.triangles.as_flattened(),clips).unwrap();
        let i = r.index as usize;
        let why = match r.status {
            0 => return Ok(()),
            817 => no::points(),
            818 => no::point_clip(points[i].clip),
            819 => no::rising(),
            820 | 821 => {
                let [a,b,c] = self.triangles[i];
                if r.status==820 { no::triangle(a,b,c) }
                else { no::thin_triangle(a,b,c,THINNEST) }
            }
            _ => unreachable!(),
        };
        Err(ClipError(no::space(self.name.clone(),why)))
    }

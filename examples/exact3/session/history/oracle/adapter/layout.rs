use super::*;
use ses_bindings as k;

impl<E: Carries + crate::Resolved + crate::Provenance> State<E> {
    pub(super) fn layout(&mut self, measures: &[(String, String)]) -> Result<Vec<f64>, String> {
        let mut nodes = vec![0; measures.len()];
        let mut rank = 0;
        for (target, _) in measures {
            let found = self.engine.sync(Question::Find {
                test_id: target.clone(),
            });
            self.absorb(None);
            let (response, node) = match found {
                Ok(Answered::Node(Some(id))) => (0, id),
                Ok(Answered::Node(None)) => (1, 0),
                _ => (2, 0),
            };
            let step = k::ses_history_find(&mut nodes, rank, response, node).unwrap();
            match step.tag {
                0 => rank = step.payload,
                1 => return Err(format!("no node has test ID {target:?}")),
                2 => return Err(format!("could not resolve test ID {target:?}")),
                _ => unreachable!(),
            }
        }
        let tables = self
            .engine
            .resolved()?
            .ok_or("open the app before reading layout")?;
        let mut producer = exact_scene::Producer::new(1, 1)?;
        producer.walked(tables)?;
        let scene = producer.snapshot();
        let mut values = vec![0; measures.len()];
        for (i, (target, dimension)) in measures.iter().enumerate() {
            let id = nodes[i];
            let frame = scene.window_frame(id);
            let (x, y, w, h) = frame.unwrap_or_default();
            let baseline = scene.text_baseline(id);
            match k::ses_history_layout(
                &mut values,
                i.try_into().unwrap(),
                dimension.as_bytes(),
                frame.is_some(),
                scene.navigation_covered(id),
                x,
                y,
                w,
                h,
                baseline.is_some(),
                baseline.unwrap_or_default(),
            )
            .unwrap()
            {
                0 => (),
                4 => return Err(format!("{target:?} has no layout box")),
                5 => return Err(format!("{target:?} is covered by another route")),
                6 => return Err(format!("{target:?} has no reported text baseline")),
                7 => return Err(format!("unknown layout measurement {dimension:?}")),
                _ => unreachable!(),
            }
        }
        Ok(values.into_iter().map(f64::from_bits).collect())
    }
}

use super::*;
use ses_bindings as k;

impl<E: Carries + crate::Resolved + crate::Provenance> State<E> {
    pub(super) fn layout(&mut self, measures: &[(String, String)]) -> Result<Vec<f64>, String> {
        let mut nodes = vec![0; measures.len()];
        let mut values = vec![0; measures.len()];
        let mut error = vec![0; 128];
        let mut producer: Option<exact_scene::Producer> = None;
        let mut step = k::SesHistoryMeasure::default();
        loop {
            let i = step.rank as usize;
            let (target, dimension) = measures
                .get(i)
                .map(|(a, b)| (a.as_str(), b.as_str()))
                .unwrap_or_default();
            let mut reply = k::SesHistoryFrame::default();
            match step.phase {
                0 | 7 => (),
                1 => {
                    let found = self.engine.sync(Question::Find {
                        test_id: target.into(),
                    });
                    self.absorb(None);
                    match found {
                        Ok(Answered::Node(Some(node))) => reply.node = node,
                        Ok(Answered::Node(None)) => reply.response = 1,
                        _ => reply.response = 2,
                    }
                }
                2 => match self.engine.resolved()? {
                    Some(tables) => {
                        let mut p = exact_scene::Producer::new(1, 1)?;
                        p.walked(tables)?;
                        producer = Some(p)
                    }
                    None => reply.response = 1,
                },
                3 => match producer.as_ref().unwrap().snapshot().window_frame(nodes[i]) {
                    Some((x, y, width, height)) => {
                        reply.x = x;
                        reply.y = y;
                        reply.width = width;
                        reply.height = height;
                    }
                    None => reply.response = 1,
                },
                4 => {
                    reply.response = producer
                        .as_ref()
                        .unwrap()
                        .snapshot()
                        .navigation_covered(nodes[i])
                        .into()
                }
                5 => match producer
                    .as_ref()
                    .unwrap()
                    .snapshot()
                    .text_baseline(nodes[i])
                {
                    Some(offset) => reply.offset = offset,
                    None => reply.response = 1,
                },
                6 => return Ok(values.into_iter().map(f64::from_bits).collect()),
                _ => unreachable!(),
            }
            let n = usize::try_from(
                k::ses_history_measure(
                    &mut step,
                    &reply,
                    &mut nodes,
                    &mut values,
                    target.as_bytes(),
                    dimension.as_bytes(),
                    &mut error,
                )
                .unwrap(),
            )
            .unwrap();
            if n > error.len() {
                error.resize(n, 0);
            } else if n > 0 {
                error.truncate(n);
                return Err(String::from_utf8(error).unwrap());
            }
        }
    }
}

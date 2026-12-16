        let request = engine_k::te_preparation_step(
            &mut self.job, 0, budget.remaining, budget.spent
        ).unwrap();
        match request.tag {
            1 => return Poll::Pending,
            2 => {
                budget.remaining = request.remaining;
                budget.spent = request.detail;
            }
            _ => panic!("poll after completion"),
        }
        let result = self.task.as_mut().unwrap().as_mut()
            .poll(&mut Context::from_waker(Waker::noop()));
        let event = match &result {
            Poll::Pending => 1,
            Poll::Ready(Ok(_)) => 2,
            Poll::Ready(Err(_)) => 3,
        };
        let status = engine_k::te_preparation_step(
            &mut self.job, event, budget.remaining, budget.spent
        ).unwrap();
        match (status.tag, result) {
            (1, Poll::Pending) => Poll::Pending,
            (0, Poll::Ready(Ok(value))) => Poll::Ready(Ok(value)),
            (3, Poll::Ready(Err(error))) => Poll::Ready(Err(error)),
            _ => unreachable!(),
        }
    }
}

impl<S> Drop for Preparation<S> {
    fn drop(&mut self) {
        let status = engine_k::te_preparation_step(&mut self.job, 4, 0, 0).unwrap();
        if status.tag == 4 {
            drop(self.task.take());
        }
    }
}

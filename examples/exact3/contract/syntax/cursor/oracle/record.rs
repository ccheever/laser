    #[inline(never)]
    pub(super) fn record_expression(&mut self, start: usize, expr: &mut Expr) {
        let mut pair = [0; 10];
        pair[..5].copy_from_slice(&span_words(self.tokens[start].span));
        pair[5..].copy_from_slice(&span_words(self.tokens[self.pos - 1].span));
        let rows = &mut self.expression_ranges.0;
        let count = rows.len();
        #[cfg(test)]
        let capacity = rows.capacity();
        rows.push([0; 10]);
        let r = syntax_ffi::cs_p_store_extent(
            count.try_into().unwrap(), expr.expression_id().map_or(0, |id| id.get()),
            &pair, rows.as_flattened_mut(),
        ).unwrap();
        rows.truncate(r.value as usize);
        expr.mark_expression(std::num::NonZeroU32::new(r.status).unwrap());
        #[cfg(test)]
        {
            if rows.capacity() != capacity { self.expression_work += count; }
            self.expression_work += 1;
        }
    }


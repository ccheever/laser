        let memo = cell.get();
        let page = self.slots[slot].paged_hash;
        let request = |paged| {
            crate::gc::gc_resource_hash_plan(
                content, rehash, cached, memo.is_some(), paged, memo.unwrap_or_default(),
            ).unwrap()
        };
        let mut plan = request(page.is_some());
        let mut bytes = 0;
        let mut answer = plan.digest;
        if plan.action == 3 {
            if let Some(value) = self.slots[slot].value.borrow().as_ref() {
                answer = page.unwrap()(&**value, cached);
            } else {
                plan = request(false);
            }
        }
        if plan.action == 4 {
            scratch.clear();
            self.encode(slot, scratch);
            answer = crate::gc::gc_resource_digest(scratch.as_bytes()).unwrap();
            bytes = scratch.as_bytes().len() as u64;
        }
        let result = crate::gc::gc_resource_hash_finish(plan.action, answer, bytes).unwrap();
        if !result.valid { return self.content_digest(slot); }
        if result.charged != 0 {
            store.work().add(Count::BytesHashed, result.charged);
        }
        if result.publish {
            cell.set(Some(result.digest));
        }
        result.digest

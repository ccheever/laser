// Marshal typed OperationHost calls and the vendored operation library.
use exact_operation::{self as op, Affordance, DelegationDenial as Denial, Value as Atom, Verdict};

fn owned(v: &Value) -> OwnedValue {
    match v {
        Value::String(x) => OwnedValue::Text(x.clone()),
        Value::Bool(x) => OwnedValue::Bool(*x),
        _ => OwnedValue::Int(v.as_i64().unwrap()),
    }
}
fn atom(v: &OwnedValue) -> Atom<'_> {
    match v {
        OwnedValue::Text(s) => Atom::Text(s),
        OwnedValue::Int(i) => Atom::Int(*i),
        OwnedValue::Bool(b) => Atom::Bool(*b),
    }
}
fn wire(v: Atom<'_>) -> Value {
    match v {
        Atom::Text(s) => json!(s),
        Atom::Int(i) => json!(i),
        Atom::Bool(b) => json!(b),
    }
}
fn array(v: &Value) -> &[Value] {
    v.as_array().unwrap()
}
fn named(v: &Value) -> Vec<(String, OwnedValue)> {
    array(v)
        .iter()
        .map(|a| (text(&a[0]), owned(&a[1])))
        .collect()
}
fn hex(r: CommitReceipt) -> String {
    String::from_utf8(r.to_hex().to_vec()).unwrap()
}
fn receipt(v: &Value) -> Option<CommitReceipt> {
    v.as_str().and_then(CommitReceipt::from_hex)
}
fn verdict(v: Verdict) -> (String, Option<u8>) {
    match v {
        Verdict::Changed => (symbol(2), None),
        Verdict::Unchanged => (symbol(3), None),
        Verdict::Refused(c) => (symbol(4), Some(c)),
        Verdict::NotHeld => (symbol(5), None),
        Verdict::Arguments => (symbol(6), None),
        Verdict::Stored { .. } => (symbol(7), None),
        Verdict::Fault => (symbol(8), None),
    }
}
fn denial(d: Denial, reads: usize) -> Value {
    let detail = match d {
        Denial::ReceiptDrifted {
            actual_verdict,
            actual_changed_rows,
            actual_changed_fields,
        } => json!([
            symbol(9),
            verdict(actual_verdict),
            actual_changed_rows,
            actual_changed_fields
        ]),
        Denial::ReceiptRequired => json!([symbol(10)]),
        Denial::WriteNotPermitted => json!([symbol(11)]),
        Denial::CollectionNotAllowed { collection } => {
            json!([symbol(12), collection])
        }
        Denial::RowBudgetExceeded {
            changed_rows,
            limit,
        } => json!([symbol(13), changed_rows, limit]),
        Denial::FieldBudgetExceeded {
            changed_fields,
            limit,
        } => json!([symbol(14), changed_fields, limit]),
    };
    json!({"denial":detail,"reads":reads})
}
fn diff(row: &Value) -> VerifiedDiff {
    let fields = array(&row["fields"])
        .iter()
        .map(|v| VerifiedFieldDiff {
            field: u32::try_from(number(&v["field"])).expect("invalid field id"),
            field_name: optional(&v["field_name"]),
            before: (!v["before"].is_null()).then(|| owned(&v["before"])),
            after: owned(&v["after"]),
            redacted: v["redacted"].as_bool().unwrap(),
        })
        .collect();
    VerifiedDiff {
        collection: u16::try_from(number(&row["collection"])).expect("invalid collection id"),
        collection_name: optional(&row["collection_name"]),
        key: array(&row["key"]).iter().map(owned).collect(),
        fields,
    }
}
fn change(row: &Value) -> CommittedChange {
    CommittedChange {
        collection: u16::try_from(number(&row["collection"])).expect("invalid collection id"),
        key: array(&row["key"]).iter().map(owned).collect(),
        fields: array(&row["fields"])
            .iter()
            .map(|f| (u32::try_from(number(&f[0])).expect("invalid field id"), owned(&f[2])))
            .collect(),
    }
}
impl<H: OperationHost> McpSession<H> {
    fn execute(&mut self, tag: u32, v: Value) -> Value {
        if tag == 12 {
            let args = named(&v[1]);
            let req = QueryRequest {
                query: v[0].as_str().unwrap(),
                arguments: &args,
                cursor: v[2].as_str(),
                max_rows: number(&v[3]),
            };
            return match self.host.query(&req) {
                Err(e) => json!({"err":e}),
                Ok(page) => {
                    let rows=page.rows.iter().map(|row|json!({"collection":row.collection,"cursor":row.cursor,
                        "key":row.key.iter().map(|x|wire(atom(x))).collect::<Vec<_>>(),
                        "fields":row.fields.iter().map(|(f,x)|json!([f,null,wire(atom(x))])).collect::<Vec<_>>()})).collect::<Vec<_>>();
                    json!({"rows":rows,"next":page.next_cursor})
                }
            };
        }
        if tag == 16 {
            let args = named(&v[1]);
            let diffs = array(&v[6]).iter().map(diff).collect::<Vec<_>>();
            let req = ApprovalRequest {
                operation: v[0].as_str().unwrap(),
                arguments: &args,
                receipt: receipt(&v[2]).unwrap(),
                handoff_url: v[3].as_str(),
                changed_rows: number(&v[4]),
                changed_fields: number(&v[5]),
                diffs: &diffs,
                delegate_id: v[7].as_str().unwrap(),
            };
            return json!(self.host.approve(&req).err());
        }
        if tag == 18 {
            let changes = array(&v[1]).iter().map(change).collect::<Vec<_>>();
            return json!(self.host.commit(v[0].as_str().unwrap(), &changes).err());
        }
        let list = if tag == 13 {
            array(&v)
        } else {
            std::slice::from_ref(&v)
        };
        let forms = list
            .iter()
            .map(|item| self.forms[item[0].as_str().unwrap()].form())
            .collect::<Vec<_>>();
        let args = list.iter().map(|item| named(&item[1])).collect::<Vec<_>>();
        let values = args
            .iter()
            .map(|a| a.iter().map(|(_, v)| atom(v)).collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let snapshot = self.host.snapshot();
        let mut results = Vec::new();
        for ((v, form), values) in list.iter().zip(&forms).zip(&values) {
            results.push(self.evaluate(tag, v, form, values, &snapshot));
        }
        if tag == 13 {
            Value::Array(results)
        } else {
            results.pop().unwrap()
        }
    }
    fn evaluate<'a>(
        &'a self,
        tag: u32,
        v: &Value,
        form: &'a op::form::Form<'a>,
        values: &'a [Atom<'a>],
        snapshot: &H::Snapshot<'a>,
    ) -> Value {
        let mut ev = op::Evaluation::new();
        let policy = self.policy.as_policy();
        let nonce = v[3].as_u64();
        if tag == 13 {
            let cand = op::Candidate {
                id: 0,
                form,
                arguments: values,
            };
            let mut result = [op::ProbeEntry {
                id: 0,
                affordance: Affordance::Fault,
            }];
            if let Err(e) = op::probe_affordances_with_nonce(
                &[cand],
                snapshot,
                Some(&policy),
                nonce,
                &mut ev,
                &mut result,
            ) {
                return json!({"err":e.to_string()});
            }
            return match result[0].affordance {
                Affordance::Ready {
                    effect,
                    changes,
                    changed_rows,
                    changed_fields,
                    receipt,
                } => {
                    json!({"v":symbol(15),"effect":effect_name(effect),"changes":changes,"rows":changed_rows,"fields":changed_fields,"receipt":hex(receipt)})
                }
                Affordance::Denied(d) => denial(d, 0),
                Affordance::Refused { code } => json!({"v":symbol(4),"code":code}),
                Affordance::NotHeld => json!({"v":symbol(5)}),
                Affordance::InvalidArguments => json!({"v":symbol(16)}),
                Affordance::StoredMismatch { slot, field } => {
                    json!({"v":symbol(17),"slot":slot,"field":field})
                }
                Affordance::Fault => json!({"v":symbol(8)}),
            };
        }
        if tag == 17 {
            return match op::verify_receipt_with_nonce(
                form,
                values,
                snapshot,
                receipt(&v[2]).unwrap(),
                nonce,
                &mut ev,
            ) {
                Err(e) => json!({"err":e.to_string()}),
                Ok(op::ReceiptCheck::Valid(_)) => Value::Null,
                Ok(op::ReceiptCheck::Drifted {
                    actual_verdict,
                    actual_changed_rows,
                    actual_changed_fields,
                }) => denial(
                    Denial::ReceiptDrifted {
                        actual_verdict,
                        actual_changed_rows,
                        actual_changed_fields,
                    },
                    0,
                ),
            };
        }
        let result = match tag {
            14 => {
                op::dry_run_authorized_with_nonce(form, values, snapshot, &policy, nonce, &mut ev)
            }
            15 => op::authorize_and_evaluate_with_nonce(
                form,
                values,
                snapshot,
                &policy,
                receipt(&v[2]),
                nonce,
                &mut ev,
            ),
            _ => unreachable!(),
        };
        let reads = ev.reads().count();
        match result {
            Err(e) => json!({"err":e.to_string()}),
            Ok(Err(d)) => denial(d, reads),
            Ok(Ok(dry)) => {
                let changes=ev.changes().map(|ch|json!({"collection":ch.collection,
                    "key":ch.key.iter().copied().map(wire).collect::<Vec<_>>(),
                    "fields":ch.diffs(snapshot).map(|(f,b,a)|json!([f,b.map(wire),wire(a)])).collect::<Vec<_>>()})).collect::<Vec<_>>();
                let (v, code) = verdict(dry.verdict);
                json!({"v":v,"code":code,"changes":changes,"receipt":hex(dry.receipt),"reads":reads,"rows":dry.changed_rows,"fields":dry.changed_fields,"effect":effect_name(dry.effect)})
            }
        }
    }
}

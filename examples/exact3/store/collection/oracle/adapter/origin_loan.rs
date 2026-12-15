use crate::storage::RecordLoan;
fn write_loan(w: Write) -> (u32, RecordLoan, Vec<u32>) {
    let mut loan = RecordLoan::default();
    let mut numbers = vec![];
    let tag = match w {
        Write::Add(row) => {
            loan = RecordLoan::row(&row);
            0
        }
        Write::Put(row) => {
            loan = RecordLoan::row(&row);
            1
        }
        Write::Set { key, fields } => {
            loan.values(&key);
            let (ids, values): (Vec<_>, Vec<_>) = fields.into_iter().unzip();
            numbers = ids;
            loan.values(&values);
            2
        }
        Write::Remove(key) => {
            loan.values(&key);
            3
        }
    };
    (tag, loan, numbers)
}

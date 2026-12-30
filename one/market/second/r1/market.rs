//! A market: `run` reads commands, one on each line, and writes the answers.
//!
//! With many orders at rest, most of the time would go into waiting for memory. So orders, owners
//! and price levels stand in a few vectors, and what the lines need from there is fetched ahead,
//! for many lines at once (see `Market::look_ahead`).
//!
//! `#[inline]` stands only where it makes a difference that can be measured.

use std::array::from_fn;
use std::hint::black_box;
use std::mem;

/// Orders, owners and levels refer to each other by their places in these vectors. Nothing real is
/// ever at place 0, so it stands for none.
const NONE: u32 = 0;

/// So many lines are looked at before the first of them is carried out.
const BATCH: usize = 64;

/// The word that follows `error`.
type Refusal = &'static str;

/// Carries out the commands in `text` for a market that is empty at first, and gives the length of
/// the answer. The answer is in `out` if it fits.
///
/// # Safety
///
/// `text` and `out` must point to as many bytes as their lengths say, and must not overlap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn run(text: *const u8, text_len: u32, out: *mut u8, out_len: u32) -> u32 {
    // A pointer to no bytes may be null, but a slice may not start there.
    let text = match text_len {
        0 => &[],
        len => unsafe { std::slice::from_raw_parts(text, len as usize) },
    };
    let out = match out_len {
        0 => &mut [],
        len => unsafe { std::slice::from_raw_parts_mut(out, len as usize) },
    };
    let mut reader = Reader { text, at: 0 };
    let mut market = Market::new(most_orders(text), out);
    let mut batch = [Line::EMPTY; BATCH];
    while reader.at < text.len() {
        let mut count = 0;
        while count < BATCH && reader.at < text.len() {
            batch[count] = reader.line();
            count += 1;
        }
        let batch = &mut batch[..count];
        market.look_ahead(text, batch);
        for line in batch {
            if line.count > 0
                && let Err(refusal) = market.carry_out(text, line)
            {
                market.answer.refuse(refusal);
            }
        }
    }
    market.answer.finish()
}

// -------------------------------------------------------------------------------------------------
// The text that comes in

/// No command has more words.
const MOST_WORDS: usize = 5;

#[derive(Clone, Copy)]
struct Word {
    start: usize,
    len: usize,
}

struct Line {
    /// How many words there are, also if they are too many.
    count: usize,
    words: [Word; MOST_WORDS],
    /// The second word as a number.
    id: Result<u32, Refusal>,
    /// The owner whose name is on the line, or `NONE` if it isn't known yet.
    owner: u32,
}

impl Line {
    const EMPTY: Line = Line {
        count: 0,
        words: [Word { start: 0, len: 0 }; MOST_WORDS],
        id: Err("number"),
        owner: NONE,
    };
}

struct Reader<'a> {
    text: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn line(&mut self) -> Line {
        let start = self.at;
        let rest = &self.text[start..];
        let mut last = [b'\n'; 64];
        let block = rest.first_chunk().unwrap_or_else(|| {
            last[..rest.len()].copy_from_slice(rest);
            &last
        });
        let (newlines, spaces) = masks(block);
        if newlines == 0 {
            return self.long_line();
        }
        self.at += newlines.trailing_zeros() as usize + 1;
        let before_newline = !newlines & (newlines - 1);
        let filled = before_newline & !spaces;
        let mut starts = filled & !(filled << 1);
        let mut ends = !filled & (filled << 1);
        Line {
            count: starts.count_ones() as usize,
            words: from_fn(|_| {
                let from = starts.trailing_zeros() as usize;
                let to = ends.trailing_zeros() as usize;
                starts &= starts.wrapping_sub(1);
                ends &= ends.wrapping_sub(1);
                Word {
                    start: start + from,
                    len: to - from,
                }
            }),
            ..Line::EMPTY
        }
    }

    /// Reads a line that doesn't end within 64 bytes.
    #[cold]
    #[inline(never)]
    fn long_line(&mut self) -> Line {
        let mut line = Line::EMPTY;
        loop {
            self.skip_while(|byte| byte == b' ');
            let start = self.at;
            self.skip_while(|byte| byte != b' ' && byte != b'\n');
            let len = self.at - start;
            if len == 0 {
                // Here is the newline, or the end of the text.
                self.at += 1;
                return line;
            }
            if line.count < MOST_WORDS {
                line.words[line.count] = Word { start, len };
            }
            line.count += 1;
        }
    }

    fn skip_while(&mut self, condition: impl Fn(u8) -> bool) {
        let rest = &self.text[self.at..];
        self.at += rest.iter().take_while(|&&byte| condition(byte)).count();
    }
}

/// Where the newlines are, and where the spaces are. The lowest bit stands for the first byte.
// Only on its own does this become vector instructions.
#[inline(never)]
fn masks(block: &[u8; 64]) -> (u64, u64) {
    let mask = |wanted: u8| {
        let bits: [u8; 64] = from_fn(|i| if block[i] == wanted { 1 << (i % 8) } else { 0 });
        u64::from_le_bytes(from_fn(|i| bits[8 * i..8 * i + 8].iter().sum()))
    };
    (mask(b'\n'), mask(b' '))
}

/// How many orders there can be at most.
fn most_orders(text: &[u8]) -> usize {
    // The count of a chunk fits into a byte, which makes this many times faster.
    let newlines = |chunk: &[u8]| {
        let count: u8 = chunk.iter().map(|&byte| u8::from(byte == b'\n')).sum();
        usize::from(count)
    };
    let (chunks, rest) = text.as_chunks::<192>();
    let lines = chunks.iter().map(|chunk| newlines(chunk)).sum::<usize>() + newlines(rest) + 1;
    // The shortest is `buy 1 a 0 1` with a newline.
    lines.min(text.len() / 12 + 1)
}

/// The `N` bytes from `start` on, with zeros behind the end of the text.
fn bytes_at<const N: usize>(text: &[u8], start: usize) -> [u8; N] {
    #[cold]
    #[inline(never)]
    fn at_the_end<const N: usize>(text: &[u8], start: usize) -> [u8; N] {
        from_fn(|i| text.get(start + i).copied().unwrap_or(0))
    }
    match text.get(start..).and_then(|rest| rest.first_chunk()) {
        Some(&bytes) => bytes,
        None => at_the_end(text, start),
    }
}

/// The bytes of a word in a form that is quick to compare.
#[derive(Clone, Copy, PartialEq, Default)]
struct Name(u64, u64);

const ZEROS: u64 = u64::from_ne_bytes([b'0'; 8]);

impl Word {
    fn bytes(self, text: &[u8]) -> &[u8] {
        &text[self.start..self.start + self.len]
    }

    #[inline(always)]
    fn number(self, text: &[u8]) -> Result<u32, Refusal> {
        let Word { start, len } = self;
        let value = match len {
            1..=8 => short_number(text, start, len),
            9..=10 => {
                let high = short_number(text, start, len - 8);
                let low = short_number(text, start + len - 8, 8);
                high.zip(low).map(|(high, low)| high * 100_000_000 + low)
            }
            _ => None,
        };
        value
            .and_then(|value| u32::try_from(value).ok())
            .ok_or("number")
    }

    /// Different words give different names, but all words of more than 16 bytes give the same as
    /// no word.
    fn name(self, text: &[u8]) -> Name {
        // Bytes are changed so that a space gives 0. No word has a space, so 0 can stand for what
        // is behind the word.
        const INSIDE: [[u8; 16]; 2] = [[0xff; 16], [0; 16]];
        let len = if self.len <= 16 { self.len } else { 0 };
        let inside: &[u8; 16] = INSIDE.as_flattened()[16 - len..].first_chunk().unwrap();
        let spaces = u128::from_ne_bytes([b' '; 16]);
        let bytes = u128::from_ne_bytes(bytes_at(text, self.start)) ^ spaces;
        let bytes = bytes & u128::from_ne_bytes(*inside);
        Name(bytes as u64, (bytes >> 64) as u64)
    }

    fn is_name(self, text: &[u8]) -> bool {
        let bytes = self.bytes(text);
        bytes.len() <= 16
            && bytes
                .iter()
                .all(|&byte| byte.is_ascii_alphanumeric() || byte == b'_')
    }

    fn side(self, text: &[u8]) -> Result<Side, Refusal> {
        match self.bytes(text) {
            b"buy" => Ok(Side::Buy),
            b"sell" => Ok(Side::Sell),
            _ => Err("side"),
        }
    }
}

/// The number that 1 to 8 digits make.
fn short_number(text: &[u8], start: usize, len: usize) -> Option<u64> {
    // The shift moves out what is behind the digits, and moves in zeros in front of them.
    let ones = u64::from_le_bytes(bytes_at(text, start)) ^ ZEROS;
    let ones = ones.wrapping_shl(64 - 8 * len as u32);
    // In a byte above 9, either the highest bit is set or adding 0x76 sets it. A carry disturbs
    // only bytes above such a one.
    if (ones.wrapping_add(0x7676_7676_7676_7676) | ones) & 0x8080_8080_8080_8080 != 0 {
        return None;
    }
    // Neighbours are put together: digits, then pairs, then fours. The first is in the lowest byte.
    let twos = (ones * 10 + (ones >> 8)) & 0x00ff_00ff_00ff_00ff;
    let fours = (twos * 100 + (twos >> 16)) & 0x0000_ffff_0000_ffff;
    Some((fours * 10_000 + (fours >> 32)) & 0xffff_ffff)
}

// -------------------------------------------------------------------------------------------------
// The text that goes out

const CHUNK: usize = 1 << 14;

/// The longest line is that of `owner`, with 6 + 16 + 11 + 21 + 21 + 41 + 1 bytes. The rest is for
/// `Row`, which may write more bytes than it keeps.
const LONGEST_LINE: usize = 128;

/// Collects the answer in chunks, so that only `flush` has to care about the size of `out`.
struct Answer<'a> {
    out: &'a mut [u8],
    /// How long all chunks before this one were.
    before: usize,
    chunk: [u8; CHUNK],
    /// Behind this there is always room for another line.
    used: usize,
}

impl Answer<'_> {
    #[inline(always)]
    fn row(&mut self, write: impl FnOnce(&mut Row)) {
        let room = self.chunk[self.used..].first_chunk_mut().unwrap();
        let mut row = Row { room, len: 0 };
        write(&mut row);
        row.put(b"\n");
        self.used += row.len;
        if self.used > CHUNK - LONGEST_LINE {
            self.flush();
        }
    }

    /// A line with a word and numbers.
    #[inline(always)]
    fn line(&mut self, word: &[u8], numbers: &[u64]) {
        self.row(
            #[inline(always)]
            |row| {
                row.put(word);
                for &number in numbers {
                    row.number(number);
                }
            },
        );
    }

    fn refuse(&mut self, refusal: Refusal) {
        self.row(|row| {
            row.put(b"error ");
            row.put(refusal.as_bytes());
        });
    }

    fn flush(&mut self) {
        // If a chunk has no place, the whole answer has none, and then `out` doesn't matter.
        if let Some(place) = self.out.get_mut(self.before..self.before + self.used) {
            place.copy_from_slice(&self.chunk[..self.used]);
        }
        self.before += self.used;
        self.used = 0;
    }

    fn finish(mut self) -> u32 {
        self.flush();
        u32::try_from(self.before).unwrap_or(u32::MAX)
    }
}

/// A line of the answer while it is written.
struct Row<'a> {
    room: &'a mut [u8; LONGEST_LINE],
    len: usize,
}

impl Row<'_> {
    fn put(&mut self, bytes: &[u8]) {
        self.room[self.len..self.len + bytes.len()].copy_from_slice(bytes);
        self.len += bytes.len();
    }

    /// Puts a space and a number.
    fn number(&mut self, number: u64) {
        self.put(b" ");
        self.digits(number);
    }

    #[inline(always)]
    fn digits(&mut self, number: u64) {
        if number < 100_000_000 {
            let digits = eight_digits(number);
            // Zeros in front go, but never the last digit.
            let unwanted = (digits | (1 << 56)).trailing_zeros() / 8;
            let bytes = ((digits | ZEROS) >> (8 * unwanted)).to_le_bytes();
            self.room[self.len..self.len + 8].copy_from_slice(&bytes);
            self.len += 8 - unwanted as usize;
        } else {
            self.many_digits(number);
        }
    }

    fn many_digits(&mut self, number: u64) {
        self.digits(number / 100_000_000);
        self.put(&(eight_digits(number % 100_000_000) | ZEROS).to_le_bytes());
    }

    /// Puts a space and a number that may be negative and long.
    fn cash(&mut self, cash: i128) {
        self.put(if cash < 0 { b" -" } else { b" " });
        match u64::try_from(cash.unsigned_abs()) {
            Ok(cash) => self.digits(cash),
            Err(_) => self.put(cash.unsigned_abs().to_string().as_bytes()),
        }
    }
}

/// The digits of a number below 10^8, one in each byte. The first is in the lowest byte.
fn eight_digits(number: u64) -> u64 {
    // The number is taken apart into fours, all fours at once into pairs, and all pairs into
    // digits. What is divided keeps its lane, and what remains goes into the next one. The factors
    // with the shifts stand for divisions by 100 and by 10.
    let fours = (number / 10_000) | ((number % 10_000) << 32);
    let hundreds = ((fours * 10_486) >> 20) & 0x0000_007f_0000_007f;
    let twos = hundreds | ((fours - hundreds * 100) << 16);
    let tens = ((twos * 103) >> 10) & 0x000f_000f_000f_000f;
    tens | ((twos - tens * 10) << 8)
}

// -------------------------------------------------------------------------------------------------
// The market

#[derive(Clone, Copy, PartialEq)]
enum Side {
    Buy,
    Sell,
}

impl Side {
    fn other(self) -> Side {
        match self {
            Side::Buy => Side::Sell,
            Side::Sell => Side::Buy,
        }
    }

    /// Turns the prices of sellers around, so that on both sides the best has the highest rank.
    fn rank(self, price: u32) -> u32 {
        match self {
            Side::Buy => price,
            Side::Sell => !price,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Order {
    id: u32,
    owner: u32,
    /// Where it is in the list of its owner.
    entry: u32,
    level: u32,
    /// If this is 0, the order is gone. It stays in the queue until those before it are gone too.
    quantity: u32,
    /// Who comes next in the queue of the level.
    next: u32,
}

struct Market<'a> {
    answer: Answer<'a>,
    ids: Ids,
    owners: Owners,
    orders: Vec<Order>,
    /// The first place in `orders` that is free. The others follow by `next`.
    free_order: u32,
    book: Book,
}

impl<'a> Market<'a> {
    fn new(most_orders: usize, out: &'a mut [u8]) -> Self {
        let mut orders = Vec::with_capacity(most_orders + 1);
        orders.push(Order::default());
        Market {
            answer: Answer {
                out,
                before: 0,
                chunk: [0; CHUNK],
                used: 0,
            },
            ids: Ids::new(most_orders),
            owners: Owners::new(),
            orders,
            free_order: NONE,
            book: Book::new(most_orders),
        }
    }

    /// Reads ids and names, and gets what is known about them from memory. The loops are short, so
    /// that the processor works at many rounds at once and waits for all of them together.
    fn look_ahead(&self, text: &[u8], lines: &mut [Line]) {
        let mut names = [Name::default(); BATCH];
        for (line, name) in lines.iter_mut().zip(&mut names) {
            line.id = line.words[1].number(text);
            // A name stands behind the id, or in its place.
            *name = line.words[if line.id.is_ok() { 2 } else { 1 }].name(text);
        }
        let mut orders = [NONE; BATCH];
        for (line, order) in lines.iter().zip(&mut orders) {
            *order = self.ids.guess(line.id.unwrap_or(0));
        }
        // Nobody needs the values, but now they are near.
        for order in orders {
            black_box(self.orders[order as usize].quantity);
        }
        for (line, &name) in lines.iter_mut().zip(&names) {
            line.owner = self.owners.guess(name);
        }
        for (line, &name) in lines.iter_mut().zip(&names) {
            if self.owners.list[line.owner as usize].name != name {
                line.owner = NONE;
            }
        }
    }

    fn carry_out(&mut self, text: &[u8], line: &Line) -> Result<(), Refusal> {
        let [command, a, b, c, d] = line.words;
        let words = |count| {
            if line.count == count {
                Ok(())
            } else {
                Err("words")
            }
        };
        match command.bytes(text) {
            command @ (b"buy" | b"sell") => {
                words(5)?;
                let side = if command == b"buy" {
                    Side::Buy
                } else {
                    Side::Sell
                };
                let id = line.id?;
                let owner = self.owner(text, b, line)?;
                self.order(id, owner, side, c.number(text)?, d.number(text)?)?;
            }
            b"now" => {
                words(5)?;
                let id = line.id?;
                let owner = self.owner(text, b, line)?;
                self.now(id, owner, c.side(text)?, d.number(text)?)?;
            }
            b"cancel" => {
                words(2)?;
                let (_, order) = self.resting(line.id?)?;
                self.cancel(order);
            }
            b"change" => {
                words(4)?;
                self.change(line.id?, b.number(text)?, c.number(text)?)?;
            }
            b"leave" => {
                words(2)?;
                let owner = self.owner(text, a, line)?;
                let count = self.leave(owner);
                self.answer.row(|row| {
                    row.put(b"left ");
                    row.put(a.bytes(text));
                    row.number(count);
                });
            }
            b"best" => {
                words(1)?;
                self.best();
            }
            b"depth" => {
                words(2)?;
                self.depth(line.id?);
            }
            b"owner" => {
                words(2)?;
                let owner = self.owner(text, a, line)?;
                let owner = &self.owners.list[owner as usize];
                self.answer.row(|row| {
                    row.put(b"owner ");
                    row.put(a.bytes(text));
                    row.number(owner.orders.into());
                    row.number(owner.bought);
                    row.number(owner.sold);
                    row.cash(owner.cash);
                });
            }
            _ => return Err("command"),
        }
        Ok(())
    }

    /// The owner with a name, who may be a new one.
    #[inline(always)]
    fn owner(&mut self, text: &[u8], name: Word, line: &Line) -> Result<u32, Refusal> {
        match line.owner {
            NONE => self.owners.find_or_add(text, name),
            owner => Ok(owner),
        }
    }

    fn order(
        &mut self,
        id: u32,
        owner: u32,
        side: Side,
        price: u32,
        quantity: u32,
    ) -> Result<(), Refusal> {
        if quantity == 0 {
            return Err("zero");
        }
        let slot = self.ids.add(id)?;
        self.answer.line(b"ok", &[id.into()]);
        let left = self.trade(id, owner, side, side.other().rank(price), quantity);
        if left > 0 {
            let entry = self.owners.new_entry(owner);
            let order = Order {
                id,
                owner,
                entry,
                quantity: left,
                ..Order::default()
            };
            self.rest(slot, side, price, order);
        }
        Ok(())
    }

    fn now(&mut self, id: u32, owner: u32, side: Side, quantity: u32) -> Result<(), Refusal> {
        if quantity == 0 {
            return Err("zero");
        }
        self.ids.add(id)?;
        self.answer.line(b"ok", &[id.into()]);
        let left = self.trade(id, owner, side, 0, quantity);
        if left > 0 {
            self.answer.line(b"unfilled", &[id.into(), left.into()]);
        }
        Ok(())
    }

    fn change(&mut self, id: u32, price: u32, quantity: u32) -> Result<(), Refusal> {
        if quantity == 0 {
            return Err("zero");
        }
        let (slot, place) = self.resting(id)?;
        self.answer.line(b"changed", &[id.into()]);
        let order = self.orders[place as usize];
        let Level {
            side,
            price: before,
            ..
        } = self.book.levels[order.level as usize];
        if price == before && quantity <= order.quantity {
            self.reduce(place, order.quantity - quantity);
            return Ok(());
        }
        self.reduce(place, order.quantity);
        let left = self.trade(id, order.owner, side, side.other().rank(price), quantity);
        if left > 0 {
            self.rest(
                slot,
                side,
                price,
                Order {
                    quantity: left,
                    ..order
                },
            );
        }
        Ok(())
    }

    /// Trades with the other side, best first, as long as the ranks there aren't below `least`.
    /// Gives the quantity that is left.
    #[inline(always)]
    fn trade(&mut self, id: u32, owner: u32, side: Side, least: u32, quantity: u32) -> u32 {
        let other = side.other();
        let mut left = quantity;
        while left > 0 {
            let best = self.book.best[other as usize];
            let price = self.book.levels[best as usize].price;
            if best == NONE || other.rank(price) < least {
                break;
            }
            let place = self.first(best);
            let resting = self.orders[place as usize];
            if resting.owner == owner {
                self.cancel(place);
                continue;
            }
            let traded = left.min(resting.quantity);
            left -= traded;
            let numbers = [id, resting.id, price, traded];
            self.answer.line(b"trade", &numbers.map(u64::from));
            self.owners.list[owner as usize].traded(side, price, traded);
            self.owners.list[resting.owner as usize].traded(other, price, traded);
            self.reduce(place, traded);
        }
        left
    }

    /// The first order at a level that isn't gone.
    fn first(&mut self, level: u32) -> u32 {
        let level = &mut self.book.levels[level as usize];
        loop {
            let place = level.first;
            let order = &mut self.orders[place as usize];
            if order.quantity > 0 {
                return place;
            }
            level.first = mem::replace(&mut order.next, self.free_order);
            self.free_order = place;
        }
    }

    /// Takes a part of its quantity from an order. If nothing is left, the order is gone.
    #[inline(always)]
    fn reduce(&mut self, place: u32, quantity: u32) {
        let order = &mut self.orders[place as usize];
        let level = &mut self.book.levels[order.level as usize];
        order.quantity -= quantity;
        level.quantity -= u64::from(quantity);
        if order.quantity > 0 {
            return;
        }
        self.owners.entries[order.entry as usize] = NONE;
        self.owners.list[order.owner as usize].orders -= 1;
        level.orders -= 1;
        if level.orders == 0 {
            // All in the queue are gone, so the whole queue goes to the free places.
            let (first, last, level) = (level.first, level.last, order.level);
            self.orders[last as usize].next = self.free_order;
            self.free_order = first;
            self.book.remove(level);
        }
    }

    /// Lets an order rest behind all others at its price.
    #[inline(always)]
    fn rest(&mut self, slot: usize, side: Side, price: u32, mut order: Order) {
        order.level = self.book.level(side, price);
        let place = match self.free_order {
            NONE => {
                self.orders.push(order);
                self.orders.len() as u32 - 1
            }
            place => {
                let before = mem::replace(&mut self.orders[place as usize], order);
                self.free_order = before.next;
                place
            }
        };
        let level = &mut self.book.levels[order.level as usize];
        if level.orders == 0 {
            level.first = place;
        } else {
            self.orders[level.last as usize].next = place;
        }
        level.last = place;
        level.orders += 1;
        level.quantity += u64::from(order.quantity);
        self.ids.set(slot, order.id, place);
        self.owners.entries[order.entry as usize] = place;
        self.owners.list[order.owner as usize].orders += 1;
    }

    /// The slot of an id, and its order, if that rests.
    fn resting(&self, id: u32) -> Result<(usize, u32), Refusal> {
        let (slot, place) = self.ids.find(id).map_err(|_| "unknown")?;
        let order = &self.orders[place as usize];
        // If the order is gone, there may be another one at its place.
        if order.id == id && order.quantity > 0 {
            Ok((slot, place))
        } else {
            Err("unknown")
        }
    }

    #[inline(always)]
    fn cancel(&mut self, place: u32) {
        let Order { id, quantity, .. } = self.orders[place as usize];
        self.answer
            .line(b"cancelled", &[id.into(), quantity.into()]);
        self.reduce(place, quantity);
    }

    /// Cancels all orders of an owner and gives their number.
    fn leave(&mut self, owner: u32) -> u64 {
        let orders = self.owners.orders_of(owner);
        for &order in &orders {
            self.cancel(order);
        }
        self.owners.clear_entries(owner);
        orders.len() as u64
    }

    fn best(&mut self) {
        self.answer.row(|row| {
            row.put(b"best");
            for best in self.book.best {
                if best == NONE {
                    row.put(b" - -");
                } else {
                    let level = &self.book.levels[best as usize];
                    row.number(level.price.into());
                    row.number(level.quantity);
                }
            }
        });
    }

    fn depth(&mut self, most: u32) {
        for (letter, tree) in [b"B", b"S"].into_iter().zip(&self.book.trees) {
            for level in tree.best_first(most as usize) {
                let level = &self.book.levels[level as usize];
                let numbers = [level.price.into(), level.quantity, level.orders.into()];
                self.answer.line(letter, &numbers);
            }
        }
        self.answer.line(b"end", &[]);
    }
}

// -------------------------------------------------------------------------------------------------
// Finding orders and owners

/// Finds orders by their ids. All ids stay in here, since none may be used again.
struct Ids {
    /// Each is 0, or has `USED`, the place of the order, and in the lower half the id. At most half
    /// of them are in use.
    slots: Vec<u64>,
    bits: u32,
}

const USED: u64 = 1 << 63;

/// Spreads numbers over a table with 2^`bits` slots. Sixteen in a row share a cache line. The
/// factor is 2^64 divided by the golden ratio, which also spreads numbers at regular distances.
fn spread(number: u32, bits: u32) -> usize {
    let line = u64::from(number / 16).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> (64 - bits);
    line as usize ^ (number % 16) as usize
}

impl Ids {
    fn new(most: usize) -> Self {
        let bits = (2 * most).next_power_of_two().ilog2().max(4);
        Ids {
            slots: vec![0; 1 << bits],
            bits,
        }
    }

    /// Most likely the order with this id, if there is one.
    fn guess(&self, id: u32) -> u32 {
        ((self.slots[spread(id, self.bits)] & !USED) >> 32) as u32
    }

    /// The slot of an id and its order, or else the slot where the id would go.
    fn find(&self, id: u32) -> Result<(usize, u32), usize> {
        let mut slot = spread(id, self.bits);
        loop {
            let found = self.slots[slot];
            if found == 0 {
                return Err(slot);
            }
            if found as u32 == id {
                return Ok((slot, ((found & !USED) >> 32) as u32));
            }
            slot = (slot + 1) % self.slots.len();
        }
    }

    /// Adds an id that has no order yet, and gives its slot.
    fn add(&mut self, id: u32) -> Result<usize, Refusal> {
        let Err(slot) = self.find(id) else {
            return Err("used");
        };
        self.set(slot, id, NONE);
        Ok(slot)
    }

    fn set(&mut self, slot: usize, id: u32, order: u32) {
        self.slots[slot] = USED | (u64::from(order) << 32) | u64::from(id);
    }
}

#[derive(Default)]
struct Owner {
    name: Name,
    cash: i128,
    bought: u64,
    sold: u64,
    /// How many orders rest.
    orders: u32,
    /// Where the list in `entries` ends, or 0.
    end: u32,
}

impl Owner {
    fn traded(&mut self, side: Side, price: u32, quantity: u32) {
        let quantity = u64::from(quantity);
        let money = i128::from(u64::from(price) * quantity);
        match side {
            Side::Buy => {
                self.bought += quantity;
                self.cash -= money;
            }
            Side::Sell => {
                self.sold += quantity;
                self.cash += money;
            }
        }
    }
}

struct Owners {
    list: Vec<Owner>,
    /// Finds owners by their names. At most a quarter of the slots is in use.
    slots: Vec<u32>,
    /// For each owner a list of orders in the order in which their ids came, with `NONE` for those
    /// that are gone. It is in pieces, and each begins with the end of the piece before it, or 0.
    entries: Vec<u32>,
}

const PIECE: u32 = 16;

impl Owners {
    fn new() -> Self {
        Owners {
            list: vec![Owner::default()],
            slots: vec![NONE; 64],
            entries: vec![NONE; PIECE as usize],
        }
    }

    fn home(&self, name: Name) -> usize {
        let a = u128::from(name.0 ^ 0x9e37_79b9_7f4a_7c15);
        let b = u128::from(name.1 ^ 0xd1b5_4a32_d192_ed03);
        ((a * b) as u64 ^ ((a * b) >> 64) as u64) as usize % self.slots.len()
    }

    /// Most likely the owner with this name, if there is one.
    fn guess(&self, name: Name) -> u32 {
        self.slots[self.home(name)]
    }

    /// The slot of an owner, or the one where they would go.
    fn slot(&self, name: Name) -> usize {
        let mut slot = self.home(name);
        while self.slots[slot] != NONE && self.list[self.slots[slot] as usize].name != name {
            slot = (slot + 1) % self.slots.len();
        }
        slot
    }

    /// This also adds owners for commands that are refused, but nobody can tell such an owner from
    /// one who isn't there.
    fn find_or_add(&mut self, text: &[u8], word: Word) -> Result<u32, Refusal> {
        if !word.is_name(text) {
            return Err("name");
        }
        let name = word.name(text);
        let slot = self.slot(name);
        if self.slots[slot] != NONE {
            return Ok(self.slots[slot]);
        }
        let owner = self.list.len() as u32;
        self.slots[slot] = owner;
        self.list.push(Owner {
            name,
            ..Owner::default()
        });
        if self.list.len() * 4 > self.slots.len() {
            self.grow();
        }
        Ok(owner)
    }

    fn grow(&mut self) {
        self.slots = vec![NONE; self.slots.len() * 2];
        for owner in 1..self.list.len() {
            let slot = self.slot(self.list[owner].name);
            self.slots[slot] = owner as u32;
        }
    }

    /// Makes the list of an owner longer and gives the place of the new entry.
    fn new_entry(&mut self, owner: u32) -> u32 {
        let owner = &mut self.list[owner as usize];
        if owner.end.is_multiple_of(PIECE) {
            let piece = self.entries.len();
            self.entries.resize(piece + PIECE as usize, NONE);
            self.entries[piece] = owner.end;
            owner.end = piece as u32 + 1;
        }
        owner.end += 1;
        owner.end - 1
    }

    /// The resting orders of an owner, in the order in which their ids came.
    fn orders_of(&self, owner: u32) -> Vec<u32> {
        let owner = &self.list[owner as usize];
        let mut orders = Vec::with_capacity(owner.orders as usize);
        let mut end = owner.end;
        while end > 0 {
            let piece = &self.entries[start_of_piece(end) as usize..end as usize];
            orders.extend(piece[1..].iter().rev().filter(|&&order| order != NONE));
            end = piece[0];
        }
        orders.reverse();
        orders
    }

    /// Empties the list of an owner, who keeps the last piece of it.
    fn clear_entries(&mut self, owner: u32) {
        let owner = &mut self.list[owner as usize];
        if owner.end > 0 {
            let start = start_of_piece(owner.end);
            self.entries[start as usize] = 0;
            owner.end = start + 1;
        }
    }
}

fn start_of_piece(end: u32) -> u32 {
    (end - 1) / PIECE * PIECE
}

// -------------------------------------------------------------------------------------------------
// Price levels

/// The orders of one side with the same price.
struct Level {
    /// The sum over all orders.
    quantity: u64,
    price: u32,
    side: Side,
    /// How many orders rest.
    orders: u32,
    /// The queue goes from here to `last`. Some in it may be gone.
    first: u32,
    last: u32,
}

/// All levels where orders rest.
struct Book {
    levels: Vec<Level>,
    free_levels: Vec<u32>,
    /// For each side the best level, or `NONE`.
    best: [u32; 2],
    trees: [Tree; 2],
    /// Where the levels with some prices were last. This saves most ways through a tree, but there
    /// may be another level by now.
    hints: Vec<u32>,
    hint_bits: u32,
}

impl Book {
    fn new(most_orders: usize) -> Self {
        let hint_bits = most_orders.ilog2().clamp(4, 14);
        let none = Level {
            quantity: 0,
            price: 0,
            side: Side::Buy,
            orders: 0,
            first: 0,
            last: 0,
        };
        Book {
            levels: vec![none],
            free_levels: Vec::new(),
            best: [NONE; 2],
            trees: [Tree::new(), Tree::new()],
            hints: vec![NONE; 1 << hint_bits],
            hint_bits,
        }
    }

    /// The level with a price. If there is none, a new one is made for an order to come.
    fn level(&mut self, side: Side, price: u32) -> u32 {
        let slot = spread(price, self.hint_bits);
        let hint = self.hints[slot];
        let level = &self.levels[hint as usize];
        if level.price == price && level.side == side && level.orders > 0 {
            return hint;
        }
        let level = self.find_or_add(side, price);
        self.hints[slot] = level;
        level
    }

    fn find_or_add(&mut self, side: Side, price: u32) -> u32 {
        let rank = side.rank(price);
        let tree = &mut self.trees[side as usize];
        let leaf = tree.leaf(rank);
        if let Some(level) = tree.nodes[leaf as usize].get(rank) {
            return level;
        }
        let new = Level {
            quantity: 0,
            price,
            side,
            orders: 0,
            first: NONE,
            last: NONE,
        };
        let level = match self.free_levels.pop() {
            Some(level) => {
                self.levels[level as usize] = new;
                level
            }
            None => {
                self.levels.push(new);
                self.levels.len() as u32 - 1
            }
        };
        tree.insert(leaf, rank, level);
        self.best[side as usize] = tree.best();
        level
    }

    /// Drops a level where no order rests any more.
    fn remove(&mut self, level: u32) {
        let Level { side, price, .. } = self.levels[level as usize];
        let tree = &mut self.trees[side as usize];
        tree.remove(side.rank(price));
        self.best[side as usize] = tree.best();
        self.free_levels.push(level);
    }
}

/// A B+ tree with the levels of one side by rank.
struct Tree {
    nodes: Vec<Node>,
    free_nodes: Vec<u32>,
    root: u32,
    /// How many steps it is from the root to the leaves, which are the lowest nodes.
    height: u32,
    /// The leaf with the highest ranks.
    last: u32,
}

const WIDTH: usize = 16;

/// Pairs of a rank and a place, ascending, with `VOID` behind them. In a leaf the place is that of
/// the level. In a node above, it is that of the node for all ranks from this one up to the next
/// one, and the first rank is 0, since the way here has ruled out lower ones. A node is as big as a
/// cache line.
#[repr(align(128))]
struct Node([u64; WIDTH]);

const VOID: u64 = u64::MAX;

fn pair(rank: u32, place: u32) -> u64 {
    (u64::from(rank) << 32) | u64::from(place)
}

fn rank_of(pair: u64) -> u32 {
    (pair >> 32) as u32
}

impl Node {
    const EMPTY: Node = Node([VOID; WIDTH]);

    fn is_empty(&self) -> bool {
        self.0[0] == VOID
    }

    fn is_full(&self) -> bool {
        self.0[WIDTH - 1] != VOID
    }

    /// The pairs with ranks up to this one.
    fn upto(&self, rank: u32) -> &[u64] {
        &self.0[..self
            .0
            .partition_point(|&other| other < pair(rank, u32::MAX))]
    }

    /// The place for a rank, if the rank is there.
    fn get(&self, rank: u32) -> Option<u32> {
        self.upto(rank)
            .last()
            .filter(|&&pair| rank_of(pair) == rank)
            .map(|&pair| pair as u32)
    }

    /// The node for a rank below this one.
    fn below(&self, rank: u32) -> u32 {
        *self.upto(rank).last().unwrap() as u32
    }

    // Nobody can foretell where a rank belongs, so the next two do without branches.

    fn insert(&mut self, new: u64) {
        for i in (1..WIDTH).rev() {
            self.0[i] = self.0[i].min(new).max(self.0[i - 1]);
        }
        self.0[0] = self.0[0].min(new);
    }

    fn remove(&mut self, rank: u32) {
        for i in 0..WIDTH - 1 {
            self.0[i] = if self.0[i] < pair(rank, 0) {
                self.0[i]
            } else {
                self.0[i + 1]
            };
        }
        self.0[WIDTH - 1] = VOID;
    }
}

impl Tree {
    fn new() -> Self {
        Tree {
            nodes: vec![Node::EMPTY],
            free_nodes: Vec::new(),
            root: 0,
            height: 0,
            last: 0,
        }
    }

    /// The level with the highest rank, or `NONE`.
    fn best(&self) -> u32 {
        self.nodes[self.last as usize]
            .upto(u32::MAX)
            .last()
            .map_or(NONE, |&pair| pair as u32)
    }

    /// The leaf where a rank is or belongs.
    fn leaf(&self, rank: u32) -> u32 {
        // Most changes are near the best price.
        if !self.nodes[self.last as usize].upto(rank).is_empty() {
            return self.last;
        }
        let mut node = self.root;
        for _ in 0..self.height {
            node = self.nodes[node as usize].below(rank);
        }
        node
    }

    /// Puts in a rank that isn't there. Its leaf is known.
    fn insert(&mut self, leaf: u32, rank: u32, level: u32) {
        let leaf = if self.nodes[leaf as usize].is_full() {
            self.make_room(rank)
        } else {
            leaf
        };
        self.nodes[leaf as usize].insert(pair(rank, level));
    }

    /// Splits all full nodes on the way to the leaf where a rank belongs, and gives the leaf.
    fn make_room(&mut self, rank: u32) -> u32 {
        if self.nodes[self.root as usize].is_full() {
            let mut root = Node::EMPTY;
            root.insert(pair(0, self.root));
            self.root = self.add_node(root);
            self.height += 1;
        }
        let mut node = self.root;
        for height in (0..self.height).rev() {
            let below = self.nodes[node as usize].below(rank);
            if self.nodes[below as usize].is_full() {
                self.split(node, below, height);
            }
            node = self.nodes[node as usize].below(rank);
        }
        node
    }

    /// Moves the upper half of a full node into a new one.
    fn split(&mut self, above: u32, node: u32, height: u32) {
        let mut upper = Node::EMPTY;
        let half = &mut self.nodes[node as usize].0[WIDTH / 2..];
        upper.0[..WIDTH / 2].copy_from_slice(half);
        half.fill(VOID);
        let rank = rank_of(upper.0[0]);
        if height > 0 {
            upper.0[0] = pair(0, upper.0[0] as u32);
        }
        let upper = self.add_node(upper);
        self.nodes[above as usize].insert(pair(rank, upper));
        if node == self.last {
            self.last = upper;
        }
    }

    fn add_node(&mut self, node: Node) -> u32 {
        match self.free_nodes.pop() {
            Some(place) => {
                self.nodes[place as usize] = node;
                place
            }
            None => {
                self.nodes.push(node);
                self.nodes.len() as u32 - 1
            }
        }
    }

    /// Takes out a rank that is there.
    fn remove(&mut self, rank: u32) {
        let leaf = self.leaf(rank);
        self.nodes[leaf as usize].remove(rank);
        if self.nodes[leaf as usize].is_empty() {
            self.drop_leaf(rank);
        }
    }

    /// Takes out the empty leaf where a rank belonged. Nodes stay as long as they aren't empty.
    fn drop_leaf(&mut self, rank: u32) {
        if self.drop_below(self.root, self.height, rank) {
            self.height = 0;
        }
        self.last = self.root;
        for _ in 0..self.height {
            self.last = self.nodes[self.last as usize].below(u32::MAX);
        }
    }

    /// Takes the empty leaf out of the part of the tree below a node, and gives whether that node
    /// is empty now.
    fn drop_below(&mut self, node: u32, height: u32, rank: u32) -> bool {
        if height == 0 {
            return true;
        }
        let &found = self.nodes[node as usize].upto(rank).last().unwrap();
        if !self.drop_below(found as u32, height - 1, rank) {
            return false;
        }
        self.free_nodes.push(found as u32);
        let node = &mut self.nodes[node as usize];
        node.remove(rank_of(found));
        if node.is_empty() {
            return true;
        }
        node.0[0] = pair(0, node.0[0] as u32);
        false
    }

    /// The levels with the highest ranks.
    fn best_first(&self, most: usize) -> Vec<u32> {
        let mut levels = Vec::new();
        self.collect(self.root, self.height, most, &mut levels);
        levels
    }

    fn collect(&self, node: u32, height: u32, most: usize, levels: &mut Vec<u32>) {
        for &pair in self.nodes[node as usize].upto(u32::MAX).iter().rev() {
            if levels.len() == most {
                return;
            }
            if height == 0 {
                levels.push(pair as u32);
            } else {
                self.collect(pair as u32, height - 1, most, levels);
            }
        }
    }
}

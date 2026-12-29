//! A matching engine: `run` reads commands, one on each line, and writes the answers.
//!
//! `Text` turns the lines into `Command`s, `Market` obeys them, `Answer` holds what they say.

use std::hint::black_box;

/// Reads `text_len` bytes of commands and writes at most `out_len` bytes of answers.
/// Gives the length of the whole answer, or `u32::MAX` if that doesn't fit into 32 bits.
///
/// # Safety
/// `text` must be readable for `text_len` bytes, `out` writable for `out_len` bytes,
/// and the two must not overlap. Either may be null if its length is 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn run(text: *const u8, text_len: u32, out: *mut u8, out_len: u32) -> u32 {
    let text = match text_len {
        0 => &[],
        _ => unsafe { std::slice::from_raw_parts(text, text_len as usize) },
    };
    let out = match out_len {
        0 => &mut [],
        _ => unsafe { std::slice::from_raw_parts_mut(out, out_len as usize) },
    };
    answer_all(text, out)
}

/// How many commands are read before they are obeyed, see `Market::look_ahead`.
const BATCH: usize = 32;

fn answer_all(text: &[u8], out: &mut [u8]) -> u32 {
    let mut text = Text { bytes: text, at: 0 };
    let mut market = Market::new(text.bytes, out);
    let mut batch = Vec::with_capacity(BATCH);
    // Once the answer is too long for the result, going on is of no use and could take very long.
    while market.answer.len < u32::MAX as usize {
        batch.clear();
        while batch.len() < BATCH
            && let Some(line) = text.next_line()
        {
            if line.count > 0 {
                batch.push(text.command(&line));
            }
        }
        if batch.is_empty() {
            return market.answer.len as u32;
        }
        market.look_ahead(&batch);
        for command in &batch {
            if let Err(Refused(why)) = command.and_then(|command| market.obey(command)) {
                market.answer.line("error", |l| l.word(why));
            }
        }
    }
    u32::MAX
}

// ---------------------------------------------------------------- Reading

#[derive(Clone, Copy)]
enum Command {
    /// `buy` and `sell`
    Enter {
        id: u32,
        owner: Name,
        side: Side,
        price: u32,
        qty: u32,
    },
    Now {
        id: u32,
        owner: Name,
        side: Side,
        qty: u32,
    },
    Cancel {
        id: u32,
    },
    Change {
        id: u32,
        price: u32,
        qty: u32,
    },
    Leave {
        owner: Name,
    },
    Best,
    Depth {
        levels: u32,
    },
    Owner {
        owner: Name,
    },
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Side {
    #[default]
    Buy,
    Sell,
}

impl Side {
    fn other(self) -> Side {
        if self == Side::Buy { Side::Sell } else { Side::Buy }
    }

    /// Whether an order of this side at `price` comes before one at `than`.
    fn is_better(self, price: u32, than: u32) -> bool {
        if self == Side::Buy { price > than } else { price < than }
    }
}

/// The bytes of a name, the first one lowest, and zeros behind them.
#[derive(Clone, Copy)]
struct Name(u128);

/// Why a command is refused, as the answer says it.
#[derive(Clone, Copy)]
struct Refused(&'static str);

struct Text<'a> {
    bytes: &'a [u8],
    at: usize,
}

#[derive(Clone, Copy, Default)]
struct Word {
    start: usize,
    len: usize,
}

/// No command has more than five words, so more are only counted.
#[derive(Default)]
struct Line {
    words: [Word; 5],
    count: usize,
}

impl Text<'_> {
    fn next_line(&mut self) -> Option<Line> {
        if self.at >= self.bytes.len() {
            return None;
        }
        let mut line = Line::default();
        loop {
            match self.load(self.at) {
                [b' '] => self.at += 1,
                [b'\n'] => {
                    self.at += 1;
                    return Some(line);
                }
                _ => {
                    let word = Word { start: self.at, len: self.word_len(self.at) };
                    if let Some(place) = line.words.get_mut(line.count) {
                        *place = word;
                    }
                    line.count += 1;
                    self.at += word.len;
                }
            }
        }
    }

    fn word_len(&self, start: usize) -> usize {
        let mut end = start;
        loop {
            let bytes = u64::from_le_bytes(self.load(end));
            let ends = zero_bytes(bytes ^ repeat(b' ')) | zero_bytes(bytes ^ repeat(b'\n'));
            if ends != 0 {
                return end - start + ends.trailing_zeros() as usize / 8;
            }
            end += 8;
        }
    }

    /// The `N` bytes from `at` on, as if the text went on with line ends.
    #[inline(always)]
    fn load<const N: usize>(&self, at: usize) -> [u8; N] {
        match self.bytes[at.min(self.bytes.len())..].first_chunk() {
            Some(bytes) => *bytes,
            None => self.load_at_end(at),
        }
    }

    #[cold]
    fn load_at_end<const N: usize>(&self, at: usize) -> [u8; N] {
        std::array::from_fn(|i| *self.bytes.get(at + i).unwrap_or(&b'\n'))
    }

    /// The words are looked at in the order in which the fields are written here.
    fn command(&self, line: &Line) -> Result<Command, Refused> {
        let [first, a, b, c, d] = line.words;
        let words = |count| {
            if line.count == count { Ok(()) } else { Err(Refused("words")) }
        };
        let enter = |side| {
            words(5)?;
            Ok(Command::Enter {
                id: self.number(a)?,
                owner: self.name(b)?,
                side,
                price: self.number(c)?,
                qty: self.quantity(d)?,
            })
        };
        match self.slice(first) {
            b"buy" => enter(Side::Buy),
            b"sell" => enter(Side::Sell),
            b"now" => {
                words(5)?;
                Ok(Command::Now {
                    id: self.number(a)?,
                    owner: self.name(b)?,
                    side: self.side(c)?,
                    qty: self.quantity(d)?,
                })
            }
            b"cancel" => {
                words(2)?;
                Ok(Command::Cancel { id: self.number(a)? })
            }
            b"change" => {
                words(4)?;
                Ok(Command::Change {
                    id: self.number(a)?,
                    price: self.number(b)?,
                    qty: self.quantity(c)?,
                })
            }
            b"leave" => {
                words(2)?;
                Ok(Command::Leave { owner: self.name(a)? })
            }
            b"best" => {
                words(1)?;
                Ok(Command::Best)
            }
            b"depth" => {
                words(2)?;
                Ok(Command::Depth { levels: self.number(a)? })
            }
            b"owner" => {
                words(2)?;
                Ok(Command::Owner { owner: self.name(a)? })
            }
            _ => Err(Refused("command")),
        }
    }

    fn slice(&self, word: Word) -> &[u8] {
        &self.bytes[word.start..word.start + word.len]
    }

    fn side(&self, word: Word) -> Result<Side, Refused> {
        match self.slice(word) {
            b"buy" => Ok(Side::Buy),
            b"sell" => Ok(Side::Sell),
            _ => Err(Refused("side")),
        }
    }

    fn name(&self, word: Word) -> Result<Name, Refused> {
        if word.len > 16 {
            return Err(Refused("name"));
        }
        let bytes =
            u128::from_le_bytes(self.load(word.start)) & (u128::MAX >> (128 - 8 * word.len));
        // In ASCII, a small letter is the capital one plus 0x20.
        let good = between(bytes | repeat16(0x20), b'a', b'z')
            | between(bytes, b'0', b'9')
            | between(bytes, b'_', b'_');
        if good.count_ones() as usize == word.len { Ok(Name(bytes)) } else { Err(Refused("name")) }
    }

    /// Always the last word of a command, so all others are known to be right when it is 0.
    fn quantity(&self, word: Word) -> Result<u32, Refused> {
        match self.number(word)? {
            0 => Err(Refused("zero")),
            qty => Ok(qty),
        }
    }

    fn number(&self, word: Word) -> Result<u32, Refused> {
        let Word { start, len } = word;
        let number = match len {
            1..=8 => self.digits(start, len),
            9..=10 => {
                let (high, low) = (self.digits(start, len - 8), self.digits(start + len - 8, 8));
                high.zip(low).map(|(high, low)| high * 100_000_000 + low)
            }
            _ => None,
        };
        number.and_then(|n| u32::try_from(n).ok()).ok_or(Refused("number"))
    }

    /// The number that 1 to 8 digits make.
    fn digits(&self, start: usize, len: usize) -> Option<u64> {
        // The last digit becomes the highest byte, and zeros come in front.
        let digits = (u64::from_le_bytes(self.load(start)) ^ repeat(b'0')) << (64 - 8 * len);
        let above_9 = (digits.wrapping_add(repeat(0x7f - 9)) | digits) & repeat(0x80);
        if above_9 != 0 {
            return None;
        }
        // Each step joins two neighbours, everywhere at once.
        let pairs = (digits * 10 + (digits >> 8)) & 0x00ff_00ff_00ff_00ff;
        let fours = (pairs * 100 + (pairs >> 16)) & 0x0000_ffff_0000_ffff;
        Some((fours * 10_000 + (fours >> 32)) & 0xffff_ffff)
    }
}

const fn repeat(byte: u8) -> u64 {
    u64::from_ne_bytes([byte; 8])
}

const fn repeat16(byte: u8) -> u128 {
    u128::from_ne_bytes([byte; 16])
}

/// Marks the bytes that are 0 with their highest bit. Marks above the lowest one may be wrong.
fn zero_bytes(x: u64) -> u64 {
    x.wrapping_sub(repeat(1)) & !x & repeat(0x80)
}

/// Marks the bytes from `low` to `high`, both below 0x80, with their highest bit.
fn between(x: u128, low: u8, high: u8) -> u128 {
    let ascii = x & repeat16(0x7f);
    let from_low = ascii + repeat16(0x80 - low);
    let above_high = ascii + repeat16(0x7f - high);
    from_low & !above_high & !x & repeat16(0x80)
}

// ---------------------------------------------------------------- Writing

/// The answers so far. `len` goes on counting when `out` is full.
struct Answer<'a> {
    out: &'a mut [u8],
    len: usize,
}

/// More than the longest line, that of `owner`, can have.
const MAX_LINE: usize = 128;

struct Writer<'a> {
    room: &'a mut [u8; MAX_LINE],
    len: usize,
}

impl Answer<'_> {
    #[inline(always)]
    fn line(&mut self, first: &str, rest: impl Fn(&mut Writer)) {
        match self.out.get_mut(self.len..).and_then(|out| out.first_chunk_mut()) {
            Some(room) => self.len += Writer::line(room, first, rest),
            None => self.line_at_end(first, rest),
        }
    }

    #[cold]
    #[inline(never)]
    fn line_at_end(&mut self, first: &str, rest: impl Fn(&mut Writer)) {
        let mut room = [0; MAX_LINE];
        let len = Writer::line(&mut room, first, rest);
        if let Some(out) = self.out.get_mut(self.len..self.len + len) {
            out.copy_from_slice(&room[..len]);
        }
        self.len += len;
    }
}

impl Writer<'_> {
    /// Writes a line and gives its length.
    #[inline(always)]
    fn line(room: &mut [u8; MAX_LINE], first: &str, rest: impl Fn(&mut Writer)) -> usize {
        let mut line = Writer { room, len: 0 };
        line.bytes(first.as_bytes());
        rest(&mut line);
        line.bytes(b"\n");
        line.len
    }

    #[inline(always)]
    fn bytes(&mut self, bytes: &[u8]) {
        self.room[self.len..self.len + bytes.len()].copy_from_slice(bytes);
        self.len += bytes.len();
    }

    #[inline(always)]
    fn word(&mut self, word: &str) {
        self.bytes(b" ");
        self.bytes(word.as_bytes());
    }

    fn name(&mut self, name: Name) {
        self.bytes(b" ");
        self.bytes(&name.0.to_le_bytes());
        self.len -= name.0.leading_zeros() as usize / 8;
    }

    #[inline(always)]
    fn number(&mut self, n: impl Into<u64>) {
        self.bytes(b" ");
        self.digits(n.into());
    }

    fn signed(&mut self, n: i128) {
        const SPLIT: u128 = 10_u128.pow(16);
        self.bytes(if n < 0 { b" -" } else { b" " });
        let n = n.unsigned_abs();
        match u64::try_from(n) {
            Ok(n) => self.digits(n),
            Err(_) => {
                // Less than 2^32 trades of less than 2^64 each: the high part fits.
                self.digits((n / SPLIT) as u64);
                let low = (n % SPLIT) as u64;
                self.bytes(&eight_digits(low / 100_000_000).to_le_bytes());
                self.bytes(&eight_digits(low % 100_000_000).to_le_bytes());
            }
        }
    }

    fn digits(&mut self, n: u64) {
        if n < 100_000_000 {
            let digits = eight_digits(n);
            // At least one digit stays, also if it is a 0.
            let zeros = ((digits ^ repeat(b'0')) | (1 << 56)).trailing_zeros() / 8;
            self.bytes(&(digits >> (8 * zeros)).to_le_bytes());
            self.len -= zeros as usize;
        } else {
            self.digits(n / 100_000_000);
            self.bytes(&eight_digits(n % 100_000_000).to_le_bytes());
        }
    }
}

/// The digits of a number below 100 000 000, the first one in the lowest byte.
fn eight_digits(n: u64) -> u64 {
    // Each step halves all parts at once. x * 10486 >> 20 is x / 100 for x below 10000, and
    // x * 103 >> 10 is x / 10 for x below 100.
    let fours = (n / 10_000) | ((n % 10_000) << 32);
    let hundreds = ((fours * 10_486) >> 20) & 0x0000_007f_0000_007f;
    let pairs = hundreds | ((fours - hundreds * 100) << 16);
    let tens = ((pairs * 103) >> 10) & 0x000f_000f_000f_000f;
    let ones = pairs - tens * 10;
    (tens | (ones << 8)) + repeat(b'0')
}

// ---------------------------------------------------------------- The market

/// Stands for no order, no level and no owner. Index 0 of the three vectors is kept for it.
const NONE: u32 = 0;

#[derive(Clone, Copy, Default)]
struct Order {
    id: u32,
    /// 0 if this place in `Market::orders` is free.
    qty: u32,
    owner: u32,
    level: u32,
    /// The neighbours at the same price.
    before: u32,
    behind: u32,
    /// The neighbours among the orders of the owner, by when their ids came.
    older: u32,
    newer: u32,
}

/// The orders at one price. They are all of one side, as a buyer and a seller would have traded.
#[derive(Clone, Copy, Default)]
struct Level {
    price: u32,
    side: Side,
    orders: u32,
    first: u32,
    last: u32,
    qty: u64,
}

#[derive(Clone, Copy, Default)]
struct Owner {
    bought: u64,
    sold: u64,
    cash: i128,
    orders: u32,
    oldest: u32,
    newest: u32,
}

struct Market<'a> {
    orders: Vec<Order>,
    /// The places in `orders` that can be used again.
    free: Vec<u32>,
    /// One for each price that ever had an order.
    levels: Vec<Level>,
    owners: Vec<Owner>,
    /// The best level of each side.
    best: [u32; 2],
    /// The prices that have orders now, of both sides.
    prices: PriceSet,
    /// Has all ids that were ever accepted. If an order is gone, another one may be in its place now.
    order_of: Table<u32, u32>,
    level_of: Table<u32, u32>,
    owner_of: Table<u128, u32>,
    answer: Answer<'a>,
}

impl<'a> Market<'a> {
    fn new(text: &[u8], out: &'a mut [u8]) -> Self {
        // Nobody knows the address before, so nobody can prepare keys that collide.
        let seed = text.as_ptr() as u64;
        Market {
            orders: vec![Order::default()],
            free: Vec::new(),
            levels: vec![Level::default()],
            owners: vec![Owner::default()],
            best: [NONE; 2],
            prices: PriceSet::new(seed),
            // A line with an order usually has about 32 bytes.
            order_of: Table::new(text.len() / 32, seed),
            level_of: Table::new(0, seed),
            owner_of: Table::new(0, seed),
            answer: Answer { out, len: 0 },
        }
    }

    /// Loads what the commands will need and changes nothing. With many orders, most of the time
    /// goes into waiting for memory. Here the processor can wait for many commands at once.
    fn look_ahead(&self, commands: &[Result<Command, Refused>]) {
        for command in commands.iter().flatten() {
            match *command {
                Command::Enter { id, owner, .. } | Command::Now { id, owner, .. } => {
                    self.order_of.look_at(id);
                    self.owner_of.look_at(owner.0);
                }
                Command::Cancel { id } | Command::Change { id, .. } => self.order_of.look_at(id),
                Command::Leave { owner } | Command::Owner { owner } => {
                    self.owner_of.look_at(owner.0)
                }
                Command::Best | Command::Depth { .. } => (),
            }
        }
        // New orders are linked to the last ones of the owner and the level, old ones are taken out
        // from between their neighbours.
        let old: [u32; BATCH] = std::array::from_fn(|i| match commands.get(i) {
            Some(&Ok(Command::Enter { owner, price, .. })) => {
                let owner = self.owners[self.owner_of.get(owner.0) as usize];
                let level = self.levels[self.level_of.get(price) as usize];
                black_box(self.orders[owner.newest as usize].id);
                black_box(self.orders[level.last as usize].id);
                NONE
            }
            Some(&Ok(Command::Cancel { id } | Command::Change { id, .. })) => self.order_of.get(id),
            _ => NONE,
        });
        for index in old {
            black_box(self.orders[index as usize].id);
        }
        for index in old {
            let order = self.orders[index as usize];
            black_box(self.levels[order.level as usize].price);
            black_box(self.owners[order.owner as usize].orders);
            for neighbour in [order.before, order.behind, order.older, order.newer] {
                black_box(self.orders[neighbour as usize].id);
            }
        }
    }

    fn obey(&mut self, command: Command) -> Result<(), Refused> {
        match command {
            Command::Enter { id, owner, side, price, qty } => {
                self.enter(id, owner, side, Some(price), qty)?
            }
            Command::Now { id, owner, side, qty } => self.enter(id, owner, side, None, qty)?,
            Command::Cancel { id } => self.cancel(self.resting(id)?),
            Command::Change { id, price, qty } => self.change(self.resting(id)?, price, qty),
            Command::Leave { owner } => self.leave(owner),
            Command::Best => self.show_best(),
            Command::Depth { levels } => self.show_depth(levels),
            Command::Owner { owner } => self.show_owner(owner),
        }
        Ok(())
    }

    fn resting(&self, id: u32) -> Result<u32, Refused> {
        let index = self.order_of.get(id);
        let order = &self.orders[index as usize];
        if order.id == id && order.qty > 0 { Ok(index) } else { Err(Refused("unknown")) }
    }

    /// A new order. Without a price, it trades at any and what is left of it doesn't rest.
    fn enter(
        &mut self,
        id: u32,
        name: Name,
        side: Side,
        price: Option<u32>,
        qty: u32,
    ) -> Result<(), Refused> {
        let id_place = self.order_of.place(id);
        if self.order_of.value(id_place) != NONE {
            return Err(Refused("used"));
        }
        let owner = self.owner(name);
        let order = self.add_order(id, owner);
        self.order_of.set(id_place, id, order);
        self.answer.line("ok", |l| l.number(id));
        let any_price = if side == Side::Buy { u32::MAX } else { 0 };
        let left = self.trade(id, owner, side, price.unwrap_or(any_price), qty);
        match price {
            Some(price) if left > 0 => self.join_level(order, side, price, left),
            _ => {
                self.drop_order(order);
                if left > 0 {
                    self.answer.line("unfilled", |l| {
                        l.number(id);
                        l.number(left);
                    });
                }
            }
        }
        Ok(())
    }

    fn change(&mut self, index: u32, price: u32, qty: u32) {
        let order = self.orders[index as usize];
        let level = self.levels[order.level as usize];
        self.answer.line("changed", |l| l.number(order.id));
        if price == level.price && qty <= order.qty {
            self.reduce(index, order.qty - qty);
            return;
        }
        self.leave_level(index);
        let left = self.trade(order.id, order.owner, level.side, price, qty);
        if left > 0 {
            self.join_level(index, level.side, price, left);
        } else {
            self.drop_order(index);
        }
    }

    /// Trades with resting orders of the other side and gives the quantity that is left.
    fn trade(&mut self, id: u32, owner: u32, side: Side, limit: u32, mut qty: u32) -> u32 {
        while qty > 0 {
            let best = self.best[side.other() as usize];
            let Level { price, first, .. } = self.levels[best as usize];
            if best == NONE || side.is_better(price, limit) {
                break;
            }
            let resting = self.orders[first as usize];
            if resting.owner == owner {
                self.cancel(first);
                continue;
            }
            let traded = qty.min(resting.qty);
            qty -= traded;
            self.answer.line("trade", |l| {
                l.number(id);
                l.number(resting.id);
                l.number(price);
                l.number(traded);
            });
            let (buyer, seller) =
                if side == Side::Buy { (owner, resting.owner) } else { (resting.owner, owner) };
            let cash = price as i128 * traded as i128;
            let buyer = &mut self.owners[buyer as usize];
            buyer.bought += traded as u64;
            buyer.cash -= cash;
            let seller = &mut self.owners[seller as usize];
            seller.sold += traded as u64;
            seller.cash += cash;
            if traded == resting.qty {
                self.remove(first);
            } else {
                self.reduce(first, traded);
            }
        }
        qty
    }

    fn cancel(&mut self, index: u32) {
        let Order { id, qty, .. } = self.orders[index as usize];
        self.answer.line("cancelled", |l| {
            l.number(id);
            l.number(qty);
        });
        self.remove(index);
    }

    fn leave(&mut self, name: Name) {
        let owner = self.owner_of.get(name.0) as usize;
        let count = self.owners[owner].orders;
        for _ in 0..count {
            self.cancel(self.owners[owner].oldest);
        }
        self.answer.line("left", |l| {
            l.name(name);
            l.number(count);
        });
    }

    fn show_best(&mut self) {
        let best = self.best.map(|level| self.levels[level as usize]);
        self.answer.line("best", |l| {
            for level in best {
                if level.orders > 0 {
                    l.number(level.price);
                    l.number(level.qty);
                } else {
                    l.word("- -");
                }
            }
        });
    }

    fn show_depth(&mut self, levels: u32) {
        for (letter, side) in [("B", Side::Buy), ("S", Side::Sell)] {
            let mut index = self.best[side as usize];
            for _ in 0..levels {
                if index == NONE {
                    break;
                }
                let level = self.levels[index as usize];
                self.answer.line(letter, |l| {
                    l.number(level.price);
                    l.number(level.qty);
                    l.number(level.orders);
                });
                index = self.next_level(level);
            }
        }
        self.answer.line("end", |_| ());
    }

    fn show_owner(&mut self, name: Name) {
        let owner = self.owners[self.owner_of.get(name.0) as usize];
        self.answer.line("owner", |l| {
            l.name(name);
            l.number(owner.orders);
            l.number(owner.bought);
            l.number(owner.sold);
            l.signed(owner.cash);
        });
    }

    fn owner(&mut self, name: Name) -> u32 {
        let place = self.owner_of.place(name.0);
        let mut owner = self.owner_of.value(place);
        if owner == NONE {
            owner = push(&mut self.owners, Owner::default());
            self.owner_of.set(place, name.0, owner);
        }
        owner
    }

    fn level(&mut self, price: u32) -> u32 {
        let place = self.level_of.place(price);
        let mut level = self.level_of.value(place);
        if level == NONE {
            level = push(&mut self.levels, Level { price, ..Level::default() });
            self.level_of.set(place, price, level);
        }
        level
    }

    /// Adds an order to those of its owner. It isn't at a level yet.
    fn add_order(&mut self, id: u32, owner: u32) -> u32 {
        let index = self.free.pop().unwrap_or_else(|| push(&mut self.orders, Order::default()));
        let owner_record = &mut self.owners[owner as usize];
        let older = std::mem::replace(&mut owner_record.newest, index);
        owner_record.orders += 1;
        if older == NONE {
            owner_record.oldest = index;
        } else {
            self.orders[older as usize].newer = index;
        }
        self.orders[index as usize] = Order { id, owner, older, ..Order::default() };
        index
    }

    /// Ends an order that isn't at a level any more.
    fn drop_order(&mut self, index: u32) {
        let Order { owner, older, newer, .. } = self.orders[index as usize];
        let owner = &mut self.owners[owner as usize];
        owner.orders -= 1;
        if older == NONE {
            owner.oldest = newer;
        } else {
            self.orders[older as usize].newer = newer;
        }
        if newer == NONE {
            owner.newest = older;
        } else {
            self.orders[newer as usize].older = older;
        }
        self.orders[index as usize].qty = 0;
        self.free.push(index);
    }

    /// Puts an order behind all others at a price.
    fn join_level(&mut self, index: u32, side: Side, price: u32, qty: u32) {
        let level_index = self.level(price);
        let level = &mut self.levels[level_index as usize];
        let order = &mut self.orders[index as usize];
        let before = std::mem::replace(&mut level.last, index);
        order.qty = qty;
        order.level = level_index;
        order.before = before;
        order.behind = NONE;
        level.orders += 1;
        level.qty += qty as u64;
        if before != NONE {
            self.orders[before as usize].behind = index;
            return;
        }
        level.first = index;
        level.side = side;
        self.prices.insert(price);
        let best = self.best[side as usize];
        if best == NONE || side.is_better(price, self.levels[best as usize].price) {
            self.best[side as usize] = level_index;
        }
    }

    fn leave_level(&mut self, index: u32) {
        let Order { level: level_index, before, behind, qty, .. } = self.orders[index as usize];
        let level = &mut self.levels[level_index as usize];
        level.orders -= 1;
        level.qty -= qty as u64;
        if before == NONE {
            level.first = behind;
        } else {
            self.orders[before as usize].behind = behind;
        }
        if behind == NONE {
            level.last = before;
        } else {
            self.orders[behind as usize].before = before;
        }
        if level.orders == 0 {
            let level = *level;
            self.prices.remove(level.price);
            if self.best[level.side as usize] == level_index {
                self.best[level.side as usize] = self.next_level(level);
            }
        }
    }

    fn remove(&mut self, index: u32) {
        self.leave_level(index);
        self.drop_order(index);
    }

    fn reduce(&mut self, index: u32, by: u32) {
        let order = &mut self.orders[index as usize];
        order.qty -= by;
        self.levels[order.level as usize].qty -= by as u64;
    }

    /// The next worse level of the same side.
    fn next_level(&self, level: Level) -> u32 {
        // The prices to buy are all below those to sell, so this never gets to the other side.
        self.prices.next(level.side, level.price).map_or(NONE, |price| self.level_of.get(price))
    }
}

fn push<T>(vec: &mut Vec<T>, value: T) -> u32 {
    vec.push(value);
    vec.len() as u32 - 1
}

// ---------------------------------------------------------------- A set of prices

/// Six layers of words with 64 bits each. In the lowest one, a bit stands for a price; in the
/// others, for a word of the layer below that isn't 0. So the way from one price to the next is
/// at most six words up and six down.
struct PriceSet {
    layers: [Table<u32, u64>; 6],
}

impl PriceSet {
    fn new(seed: u64) -> Self {
        PriceSet { layers: std::array::from_fn(|_| Table::new(0, seed)) }
    }

    fn insert(&mut self, price: u32) {
        let mut bit = price;
        for words in &mut self.layers {
            let place = words.place(bit / 64);
            let word = words.value(place);
            words.set(place, bit / 64, word | (1 << (bit % 64)));
            if word != 0 {
                break;
            }
            bit /= 64;
        }
    }

    fn remove(&mut self, price: u32) {
        let mut bit = price;
        for words in &mut self.layers {
            let place = words.place(bit / 64);
            let word = words.value(place) & !(1 << (bit % 64));
            if word != 0 {
                words.set(place, bit / 64, word);
                break;
            }
            words.remove(place);
            bit /= 64;
        }
    }

    /// The best price that is worse than `price`: the next lower one to buy, the next higher one to sell.
    fn next(&self, side: Side, price: u32) -> Option<u32> {
        let worse = |bit: u32| {
            if side == Side::Buy { (1 << bit) - 1 } else { !1 << bit }
        };
        let best = |word: u64| {
            if side == Side::Buy { word.ilog2() } else { word.trailing_zeros() }
        };
        let mut bit = price;
        for (height, words) in self.layers.iter().enumerate() {
            let word = words.get(bit / 64) & worse(bit % 64);
            if word != 0 {
                bit = bit / 64 * 64 + best(word);
                for words in self.layers[..height].iter().rev() {
                    bit = bit * 64 + best(words.get(bit));
                }
                return Some(bit);
            }
            bit /= 64;
        }
        None
    }
}

// ---------------------------------------------------------------- A hash table

/// A hash table with linear probing. A key that isn't there has the value 0.
struct Table<K, V> {
    entries: Vec<(K, V)>,
    used: usize,
    seed: u64,
}

trait Key: Copy + Default + PartialEq {
    fn hash(self, seed: u64) -> usize;
}

impl Key for u32 {
    fn hash(self, seed: u64) -> usize {
        mix(self as u64 ^ seed)
    }
}

impl Key for u128 {
    fn hash(self, seed: u64) -> usize {
        mix(mix(self as u64 ^ seed) as u64 ^ (self >> 64) as u64)
    }
}

fn mix(x: u64) -> usize {
    let product = x as u128 * 0x9e37_79b9_7f4a_7c15;
    (product as u64 ^ (product >> 64) as u64) as usize
}

impl<K: Key, V: Copy + Default + PartialEq> Table<K, V> {
    fn new(keys: usize, seed: u64) -> Self {
        let size = (2 * keys).next_power_of_two().max(16);
        Table { entries: vec![Default::default(); size], used: 0, seed }
    }

    fn mask(&self) -> usize {
        self.entries.len() - 1
    }

    fn home(&self, key: K) -> usize {
        key.hash(self.seed) & self.mask()
    }

    /// Where `key` is, or where it goes if it isn't there.
    fn place(&self, key: K) -> usize {
        let mut place = self.home(key);
        loop {
            let (k, value) = self.entries[place];
            if k == key || value == V::default() {
                return place;
            }
            place = (place + 1) & self.mask();
        }
    }

    fn value(&self, place: usize) -> V {
        self.entries[place].1
    }

    fn get(&self, key: K) -> V {
        self.value(self.place(key))
    }

    /// Loads what `place` needs first.
    fn look_at(&self, key: K) {
        black_box(self.entries[self.home(key)].1);
    }

    /// Gives a value other than 0 to a key, at the place that `place` gave for it.
    fn set(&mut self, place: usize, key: K, value: V) {
        let is_new = self.value(place) == V::default();
        self.entries[place] = (key, value);
        if is_new {
            self.used += 1;
            if self.used * 2 > self.entries.len() {
                self.grow();
            }
        }
    }

    #[cold]
    fn grow(&mut self) {
        let twice = vec![Default::default(); self.entries.len() * 2];
        for (key, value) in std::mem::replace(&mut self.entries, twice) {
            if value != V::default() {
                let place = self.place(key);
                self.entries[place] = (key, value);
            }
        }
    }

    /// Empties a place. Entries behind it move up if `place` wouldn't find them any more.
    fn remove(&mut self, mut hole: usize) {
        let mask = self.mask();
        let mut place = hole;
        loop {
            place = (place + 1) & mask;
            let (key, value) = self.entries[place];
            if value == V::default() {
                break;
            }
            let from_home = place.wrapping_sub(self.home(key)) & mask;
            if from_home >= place.wrapping_sub(hole) & mask {
                self.entries[hole] = (key, value);
                hole = place;
            }
        }
        self.entries[hole] = Default::default();
        self.used -= 1;
    }
}

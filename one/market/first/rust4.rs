//! A matching engine. `run` reads a text with commands, one on each line, and writes a text
//! with the answers.
//!
//! How long a command takes doesn't depend on how many orders rest, except when a table grows:
//! orders, owners and price levels are found with hash tables, orders wait in linked lists, and a
//! tree of fixed height finds the next best price. What counts is how many lines it answers.

use std::fmt::Write;
use std::hint::black_box;
use std::slice;

/// How many commands are read before they are obeyed. `Market::warm_up` says why.
const BATCH: usize = 32;

/// Answers the commands in `text` and gives the length of the whole answer, or 2^32 - 1 if it
/// is longer than that. If it is longer than `out_len`, what is in `out` doesn't matter.
///
/// # Safety
/// `text` and `out` must be valid for `text_len` and `out_len` bytes and must not overlap.
/// A buffer without bytes may be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn run(text: *const u8, text_len: u32, out: *mut u8, out_len: u32) -> u32 {
    let text = match text_len {
        0 => &[],
        _ => unsafe { slice::from_raw_parts(text, text_len as usize) },
    };
    let out = match out_len {
        0 => &mut [],
        _ => unsafe { slice::from_raw_parts_mut(out, out_len as usize) },
    };
    let mut commands = Commands::new(text);
    let mut market = Market::new(Answer { out, len: 0 });
    let mut batch = Vec::with_capacity(BATCH);
    loop {
        batch.extend(commands.by_ref().take(BATCH));
        if batch.is_empty() {
            break;
        }
        for command in batch.iter().flatten() {
            market.warm_up(command);
        }
        for command in batch.drain(..) {
            if let Err(refusal) = command.and_then(|command| market.obey(command)) {
                market.answer.error(refusal);
            }
        }
    }
    u32::try_from(market.answer.len).unwrap_or(u32::MAX)
}

// ---------------------------------------------------------------------------------------------
// Reading
// ---------------------------------------------------------------------------------------------

/// The word that comes after `error` in the answer to a refused command.
type Refusal = &'static str;

enum Command {
    Order(NewOrder),
    Cancel { id: u32 },
    Change { id: u32, price: u32, qty: u32 },
    Leave { owner: Name },
    Best,
    Depth { levels: u32 },
    Owner { name: Name },
}

struct NewOrder {
    id: u32,
    owner: Name,
    side: Side,
    /// `None` for `now`, which trades at any price.
    price: Option<u32>,
    qty: u32,
}

impl Command {
    /// Finds everything that can be wrong with a command but `used` and `unknown`, which depend
    /// on the market. The checks are in the order in which the first that fails counts.
    fn parse(words: &[Word]) -> Result<Command, Refusal> {
        let arguments = &words[1..];
        match words[0].text() {
            b"buy" => Command::limit_order(Side::Buy, arguments),
            b"sell" => Command::limit_order(Side::Sell, arguments),
            b"now" => {
                let [id, owner, side, qty] = exactly(arguments)?;
                Ok(Command::Order(NewOrder {
                    id: id.number()?,
                    owner: owner.name()?,
                    side: side.side()?,
                    price: None,
                    qty: qty.quantity()?,
                }))
            }
            b"cancel" => {
                let [id] = exactly(arguments)?;
                Ok(Command::Cancel { id: id.number()? })
            }
            b"change" => {
                let [id, price, qty] = exactly(arguments)?;
                Ok(Command::Change {
                    id: id.number()?,
                    price: price.number()?,
                    qty: qty.quantity()?,
                })
            }
            b"leave" => {
                let [owner] = exactly(arguments)?;
                Ok(Command::Leave { owner: owner.name()? })
            }
            b"best" => {
                let [] = exactly(arguments)?;
                Ok(Command::Best)
            }
            b"depth" => {
                let [levels] = exactly(arguments)?;
                Ok(Command::Depth { levels: levels.number()? })
            }
            b"owner" => {
                let [name] = exactly(arguments)?;
                Ok(Command::Owner { name: name.name()? })
            }
            _ => Err("command"),
        }
    }

    fn limit_order(side: Side, arguments: &[Word]) -> Result<Command, Refusal> {
        let [id, owner, price, qty] = exactly(arguments)?;
        Ok(Command::Order(NewOrder {
            id: id.number()?,
            owner: owner.name()?,
            side,
            price: Some(price.number()?),
            qty: qty.quantity()?,
        }))
    }
}

fn exactly<const N: usize>(words: &[Word]) -> Result<&[Word; N], Refusal> {
    words.try_into().map_err(|_| "words")
}

/// The commands in a text.
struct Commands<'t> {
    text: &'t [u8],
    /// Where the next word may start.
    at: usize,
    /// Where the 64 bytes start that are searched for the ends of words.
    block: usize,
    /// A bit for each of these bytes that ends a word and wasn't reached yet. Going through bits
    /// is faster than through bytes, as the processor can't guess how long a word is.
    ends: u64,
}

/// One more than the longest command has, so that too many words are noticed.
const MAX_WORDS: usize = 6;

impl Iterator for Commands<'_> {
    type Item = Result<Command, Refusal>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut words = [Word::default(); MAX_WORDS];
        let mut count = 0;
        while self.at < self.text.len() {
            let start = self.at;
            let end = self.next_end();
            self.at = end + 1;
            if start < end && count < MAX_WORDS {
                words[count] = Word::new(self.text, start, end);
                count += 1;
            }
            let ends_line = self.text.get(end) != Some(&b' ');
            if ends_line && count > 0 {
                break;
            }
        }
        if count == 0 { None } else { Some(Command::parse(&words[..count])) }
    }
}

impl<'t> Commands<'t> {
    fn new(text: &'t [u8]) -> Self {
        Commands { text, at: 0, block: 0, ends: ends_in(text) }
    }

    /// Where the next space or newline is, or the end of the text.
    fn next_end(&mut self) -> usize {
        while self.ends == 0 {
            self.block += 64;
            self.ends = ends_in(&self.text[self.block..]);
        }
        let end = self.block + self.ends.trailing_zeros() as usize;
        self.ends &= self.ends - 1;
        end
    }
}

/// A bit for each of the first 64 bytes that is a space, a newline or behind the text.
fn ends_in(text: &[u8]) -> u64 {
    match text.first_chunk::<64>() {
        Some(block) => {
            let (eights, _) = block.as_chunks::<8>();
            eights.iter().rev().fold(0, |ends, &eight| ends << 8 | ends_in_eight(eight))
        }
        None => {
            let mut block = [b'\n'; 64];
            block[..text.len()].copy_from_slice(text);
            ends_in(&block)
        }
    }
}

/// The same for 8 bytes.
fn ends_in_eight(bytes: [u8; 8]) -> u64 {
    let bytes = u64::from_le_bytes(bytes);
    // Sets the highest bit of each byte that isn't zero. No sum carries into the next byte.
    let mark_others = |bytes: u64| (bytes & each_byte(0x7f)) + each_byte(0x7f) | bytes;
    let no_space = mark_others(bytes ^ each_byte(b' '));
    let no_newline = mark_others(bytes ^ each_byte(b'\n'));
    let ends = !(no_space & no_newline) >> 7 & each_byte(1);
    // The factor moves the lowest bits of all bytes next to each other into the highest byte.
    ends.wrapping_mul(0x0102_0408_1020_4080) >> 56
}

const fn each_byte(byte: u8) -> u64 {
    u64::from_le_bytes([byte; 8])
}

#[derive(Clone, Copy, Default)]
struct Word {
    /// The first 16 bytes, with zeros after a shorter word.
    start: [u8; 16],
    len: usize,
}

impl Word {
    fn new(text: &[u8], start: usize, end: usize) -> Word {
        let len = end - start;
        let bytes = match text[start..].first_chunk::<16>() {
            Some(bytes) => u128::from_le_bytes(*bytes) & u128::MAX >> (128 - 8 * len.min(16)),
            None => {
                let mut bytes = [0; 16];
                bytes[..len].copy_from_slice(&text[start..end]);
                u128::from_le_bytes(bytes)
            }
        };
        Word { start: bytes.to_le_bytes(), len }
    }

    /// The whole word if it has at most 16 bytes, as all words that mean something have.
    fn text(&self) -> &[u8] {
        &self.start[..self.len.min(16)]
    }

    fn number(&self) -> Result<u32, Refusal> {
        let start = u128::from_le_bytes(self.start);
        let (first_8, others) = (start as u64, (start >> 64) as u64);
        let number = match self.len {
            ..=8 => parse_digits(first_8, self.len)?,
            9 => parse_digits(first_8, 8)? * 10 + parse_digits(others, 1)?,
            10 => parse_digits(first_8, 8)? * 100 + parse_digits(others, 2)?,
            _ => return Err("number"),
        };
        u32::try_from(number).map_err(|_| "number")
    }

    fn quantity(&self) -> Result<u32, Refusal> {
        match self.number()? {
            0 => Err("zero"),
            qty => Ok(qty),
        }
    }

    fn name(&self) -> Result<Name, Refusal> {
        let is_allowed = |byte: &u8| (byte.is_ascii_alphanumeric() || *byte == b'_') as u8;
        let allowed: u8 = self.start.iter().map(is_allowed).sum();
        if allowed as usize != self.len {
            return Err("name");
        }
        Ok(Name(u128::from_le_bytes(self.start)))
    }

    fn side(&self) -> Result<Side, Refusal> {
        match self.text() {
            b"buy" => Ok(Side::Buy),
            b"sell" => Ok(Side::Sell),
            _ => Err("side"),
        }
    }
}

/// Reads a number from its 1 to 8 digits, the first one in the lowest byte.
fn parse_digits(bytes: u64, len: usize) -> Result<u64, Refusal> {
    // The value of each digit, moved up so that zeros come before the first one.
    let ones = (bytes ^ each_byte(b'0')) << (64 - 8 * len);
    let above_9 = (ones.wrapping_add(each_byte(0x7f - 9)) | ones) & each_byte(0x80);
    if above_9 != 0 {
        return Err("number");
    }
    // Joins neighbours: digits, then pairs of digits, then fours.
    let pairs = (ones * 10 + (ones >> 8)) & 0x00ff_00ff_00ff_00ff;
    let fours = (pairs * 100 + (pairs >> 16)) & 0x0000_ffff_0000_ffff;
    Ok((fours * 10_000 + (fours >> 32)) & 0xffff_ffff)
}

/// The bytes of a name, the first in the lowest bits, with zeros after them.
#[derive(Clone, Copy, Default, PartialEq)]
struct Name(u128);

// ---------------------------------------------------------------------------------------------
// Answering
// ---------------------------------------------------------------------------------------------

struct Answer<'o> {
    out: &'o mut [u8],
    /// The length of the whole answer, also if it doesn't fit into `out`.
    len: usize,
}

impl Answer<'_> {
    /// Takes the next `len` bytes of the answer. Gives them if they fit into `out`.
    #[inline(always)]
    fn take(&mut self, len: usize) -> Option<&mut [u8]> {
        let start = self.len;
        self.len += len;
        self.out.get_mut(start..self.len)
    }

    #[inline(always)]
    fn text(&mut self, text: &[u8]) {
        if let Some(room) = self.take(text.len()) {
            room.copy_from_slice(text);
        }
    }

    #[inline(always)]
    fn number(&mut self, number: u64) {
        if number < 100_000_000 {
            let digits = split_digits(number);
            // The last digit is written even if it is 0.
            let zeros = (digits | 1 << 56).trailing_zeros() / 8;
            self.bytes(digits + each_byte(b'0') >> (8 * zeros), 8 - zeros as usize);
        } else {
            self.large_number(number);
        }
    }

    fn large_number(&mut self, number: u64) {
        self.number(number / 100_000_000);
        self.bytes(split_digits(number % 100_000_000) + each_byte(b'0'), 8);
    }

    /// Writes the lowest `len` of these bytes.
    #[inline(always)]
    fn bytes(&mut self, bytes: u64, len: usize) {
        let bytes = bytes.to_le_bytes();
        match self.out.get_mut(self.len..self.len + 8) {
            // Copying a fixed number is faster. The next text replaces those that are too many.
            Some(room) => {
                room.copy_from_slice(&bytes);
                self.len += len;
            }
            None => self.text(&bytes[..len]),
        }
    }

    fn signed(&mut self, number: i128) {
        if number < 0 {
            self.text(b"-");
        }
        match u64::try_from(number.unsigned_abs()) {
            Ok(small) => self.number(small),
            Err(_) => write!(self, "{}", number.unsigned_abs()).unwrap(),
        }
    }

    /// Writes a line with a word and some numbers.
    #[inline(always)]
    fn line<const N: usize>(&mut self, word: &str, numbers: [u64; N]) {
        self.text(word.as_bytes());
        for number in numbers {
            self.text(b" ");
            self.number(number);
        }
        self.text(b"\n");
    }

    fn name(&mut self, name: Name) {
        let len = 16 - name.0.leading_zeros() as usize / 8;
        self.text(&name.0.to_le_bytes()[..len]);
    }

    fn error(&mut self, refusal: Refusal) {
        self.text(b"error ");
        self.text(refusal.as_bytes());
        self.text(b"\n");
    }
}

/// The eight digits of a number below 10^8, the first one in the lowest byte.
fn split_digits(number: u64) -> u64 {
    // Splits all parts at once. The factors are 1 / 100 and 1 / 10, rounded up.
    let fours = number / 10_000 | (number % 10_000) << 32;
    let hundreds = fours * 5243 >> 19 & 0x0000_007f_0000_007f;
    let pairs = hundreds | (fours - hundreds * 100) << 16;
    let tens = pairs * 103 >> 10 & 0x000f_000f_000f_000f;
    tens | (pairs - tens * 10) << 8
}

impl Write for Answer<'_> {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        self.text(text.as_bytes());
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------------
// The market
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, Default, PartialEq)]
enum Side {
    #[default]
    Buy,
    Sell,
}

impl Side {
    fn opposite(self) -> Side {
        match self {
            Side::Buy => Side::Sell,
            Side::Sell => Side::Buy,
        }
    }

    /// Turns a price into its rank among the orders of this side, where 0 comes first, and a
    /// rank into its price.
    fn rank(self, price: u32) -> u32 {
        match self {
            Side::Buy => !price,
            Side::Sell => price,
        }
    }
}

/// The place of an order in `Market::orders`. There is no order at 0, so 0 means "none".
type Slot = u32;

/// What `Market::ids` has for an order that never rested. No order can have this slot.
const NEVER_RESTED: Slot = Slot::MAX;

/// An order that rests, or a free slot if `qty` is 0.
#[derive(Clone, Copy, Default)]
struct Order {
    id: u32,
    owner: u32,
    price: u32,
    qty: u32,
    side: Side,
    /// The neighbours in the list of the price level and in that of the owner.
    links: [Links; 2],
}

const LEVEL: usize = 0;
const OWNER: usize = 1;

#[derive(Clone, Copy, Default)]
struct Links {
    before: Slot,
    after: Slot,
}

/// A list of orders that are linked through `Order::links[KIND]`.
#[derive(Clone, Copy, Default, PartialEq)]
struct List<const KIND: usize> {
    first: Slot,
    last: Slot,
    len: u32,
}

impl<const KIND: usize> List<KIND> {
    fn append(&mut self, orders: &mut [Order], slot: Slot) {
        orders[slot as usize].links[KIND] = Links { before: self.last, after: 0 };
        match self.last {
            0 => self.first = slot,
            last => orders[last as usize].links[KIND].after = slot,
        }
        self.last = slot;
        self.len += 1;
    }

    fn remove(&mut self, orders: &mut [Order], slot: Slot) {
        let Links { before, after } = orders[slot as usize].links[KIND];
        match before {
            0 => self.first = after,
            _ => orders[before as usize].links[KIND].after = after,
        }
        match after {
            0 => self.last = before,
            _ => orders[after as usize].links[KIND].before = before,
        }
        self.len -= 1;
    }
}

#[derive(Clone, Copy, Default)]
struct Owner {
    /// The resting orders in the order in which their ids first came.
    orders: List<OWNER>,
    bought: u64,
    sold: u64,
    cash: i128,
}

/// The resting orders with the same side and price, first come first.
#[derive(Clone, Copy, Default, PartialEq)]
struct Level {
    orders: List<LEVEL>,
    qty: u64,
}

/// The resting orders of one side.
#[derive(Default)]
struct Book {
    levels: Table<u32, Level>,
    ranks: RankSet,
    best: Option<u32>,
}

impl Book {
    fn add(&mut self, rank: u32, orders: &mut [Order], slot: Slot) {
        let level = self.levels.entry(rank);
        level.qty += orders[slot as usize].qty as u64;
        level.orders.append(orders, slot);
        if level.orders.len == 1 {
            self.ranks.insert(rank);
            if self.best.is_none_or(|best| rank < best) {
                self.best = Some(rank);
            }
        }
    }

    fn remove(&mut self, rank: u32, orders: &mut [Order], slot: Slot) {
        let level = self.levels.entry(rank);
        level.qty -= orders[slot as usize].qty as u64;
        level.orders.remove(orders, slot);
        if level.orders.len == 0 {
            self.levels.remove(rank);
            self.ranks.remove(rank);
            if self.best == Some(rank) {
                self.best = self.ranks.after(rank);
            }
        }
    }
}

/// A new or changed order while it trades.
struct Taker {
    id: u32,
    owner: u32,
    side: Side,
    /// The last rank of the other side at which it trades.
    limit: u32,
}

struct Market<'o> {
    answer: Answer<'o>,
    /// The slot of each id that was ever accepted. If the order is gone, the slot may be free or
    /// have another order.
    ids: Table<u32, Slot>,
    orders: Vec<Order>,
    free: Vec<Slot>,
    /// The place in `owners` of each name in an accepted order. All other names get the owner at
    /// 0, who never has anything.
    names: Table<Name, u32>,
    owners: Vec<Owner>,
    books: [Book; 2],
}

impl<'o> Market<'o> {
    fn new(answer: Answer<'o>) -> Self {
        Market {
            answer,
            ids: Table::default(),
            orders: vec![Order::default()],
            free: Vec::new(),
            names: Table::default(),
            owners: vec![Owner::default()],
            books: Default::default(),
        }
    }

    /// Reads what `obey` will need, so that it is in the cache by then. Memory is slow, but it
    /// serves many reads at once if they are close to each other in the program, as here for a
    /// whole batch.
    fn warm_up(&self, command: &Command) {
        match *command {
            Command::Order(NewOrder { id, owner, side, price, .. }) => {
                black_box(self.ids.get(id));
                let owner = self.names.get(owner);
                self.touch(self.owners[owner as usize].orders.last);
                if let Some(price) = price {
                    let level = self.books[side as usize].levels.get(side.rank(price));
                    self.touch(level.orders.last);
                }
            }
            Command::Cancel { id } | Command::Change { id, .. } => {
                if let Ok(slot) = self.resting(id) {
                    for Links { before, after } in self.orders[slot as usize].links {
                        self.touch(before);
                        self.touch(after);
                    }
                }
            }
            _ => {}
        }
    }

    fn touch(&self, slot: Slot) {
        black_box(self.orders[slot as usize].id);
    }

    fn obey(&mut self, command: Command) -> Result<(), Refusal> {
        match command {
            Command::Order(order) => self.order(order)?,
            Command::Cancel { id } => self.cancel(self.resting(id)?),
            Command::Change { id, price, qty } => self.change(self.resting(id)?, price, qty),
            Command::Leave { owner } => self.leave(owner),
            Command::Best => self.best(),
            Command::Depth { levels } => self.depth(levels),
            Command::Owner { name } => self.owner(name),
        }
        Ok(())
    }

    fn order(&mut self, order: NewOrder) -> Result<(), Refusal> {
        let NewOrder { id, side, price, .. } = order;
        let owner = self.accept(id, order.owner)?;
        let limit = price.map_or(u32::MAX, |price| side.opposite().rank(price));
        let qty = self.trade(Taker { id, owner, side, limit }, order.qty);
        if qty > 0 {
            match price {
                Some(price) => {
                    self.rest(Order { id, owner, price, qty, side, links: Default::default() })
                }
                None => self.answer.line("unfilled", [id as u64, qty as u64]),
            }
        }
        Ok(())
    }

    fn cancel(&mut self, slot: Slot) {
        let order = &self.orders[slot as usize];
        self.answer.line("cancelled", [order.id as u64, order.qty as u64]);
        self.remove(slot);
    }

    fn change(&mut self, slot: Slot, price: u32, qty: u32) {
        let Order { id, owner, side, price: old_price, qty: old_qty, .. } =
            self.orders[slot as usize];
        self.answer.line("changed", [id as u64]);

        let book = &mut self.books[side as usize];
        if price == old_price && qty <= old_qty {
            book.levels.entry(side.rank(price)).qty -= (old_qty - qty) as u64;
            self.orders[slot as usize].qty = qty;
            return;
        }

        // It stays in the list of its owner, as its place there doesn't change.
        book.remove(side.rank(old_price), &mut self.orders, slot);
        let limit = side.opposite().rank(price);
        let qty = self.trade(Taker { id, owner, side, limit }, qty);
        self.orders[slot as usize].price = price;
        self.orders[slot as usize].qty = qty;
        if qty > 0 {
            self.books[side as usize].add(side.rank(price), &mut self.orders, slot);
        } else {
            self.release(slot);
        }
    }

    fn leave(&mut self, name: Name) {
        let owner = self.names.get(name) as usize;
        let count = self.owners[owner].orders.len;
        while self.owners[owner].orders.len > 0 {
            self.cancel(self.owners[owner].orders.first);
        }
        self.answer.text(b"left ");
        self.answer.name(name);
        self.answer.line("", [count as u64]);
    }

    fn best(&mut self) {
        self.answer.text(b"best");
        for side in [Side::Buy, Side::Sell] {
            let book = &self.books[side as usize];
            match book.best {
                Some(rank) => {
                    self.answer.text(b" ");
                    self.answer.number(side.rank(rank) as u64);
                    self.answer.text(b" ");
                    self.answer.number(book.levels.get(rank).qty);
                }
                None => self.answer.text(b" - -"),
            }
        }
        self.answer.text(b"\n");
    }

    fn depth(&mut self, levels: u32) {
        for (side, letter) in [(Side::Buy, "B"), (Side::Sell, "S")] {
            let book = &self.books[side as usize];
            let mut next = book.best;
            for _ in 0..levels {
                let Some(rank) = next else { break };
                let level = book.levels.get(rank);
                let price = side.rank(rank);
                self.answer.line(letter, [price as u64, level.qty, level.orders.len as u64]);
                next = book.ranks.after(rank);
            }
        }
        self.answer.text(b"end\n");
    }

    fn owner(&mut self, name: Name) {
        let owner = &self.owners[self.names.get(name) as usize];
        self.answer.text(b"owner ");
        self.answer.name(name);
        for number in [owner.orders.len as u64, owner.bought, owner.sold] {
            self.answer.text(b" ");
            self.answer.number(number);
        }
        self.answer.text(b" ");
        self.answer.signed(owner.cash);
        self.answer.text(b"\n");
    }

    /// Notes the id and the owner of a new order. Gives the place of the owner in `owners`.
    fn accept(&mut self, id: u32, name: Name) -> Result<u32, Refusal> {
        let slot = self.ids.entry(id);
        if *slot != 0 {
            return Err("used");
        }
        *slot = NEVER_RESTED;
        self.answer.line("ok", [id as u64]);

        let owner = self.names.entry(name);
        if *owner == 0 {
            *owner = self.owners.len() as u32;
            self.owners.push(Owner::default());
        }
        Ok(*owner)
    }

    fn resting(&self, id: u32) -> Result<Slot, Refusal> {
        let slot = self.ids.get(id);
        match self.orders.get(slot as usize) {
            Some(order) if order.id == id && order.qty > 0 => Ok(slot),
            _ => Err("unknown"),
        }
    }

    /// Trades with resting orders of the other side as long as possible. Gives the quantity that
    /// is left.
    fn trade(&mut self, taker: Taker, mut qty: u32) -> u32 {
        let maker_side = taker.side.opposite();
        while qty > 0 {
            let book = &mut self.books[maker_side as usize];
            let Some(rank) = book.best.filter(|&rank| rank <= taker.limit) else {
                break;
            };
            let level = book.levels.entry(rank);
            let slot = level.orders.first;
            let maker = &mut self.orders[slot as usize];
            if maker.owner == taker.owner {
                self.cancel(slot);
                continue;
            }

            let traded = qty.min(maker.qty);
            let (price, traded_qty) = (maker.price as u64, traded as u64);
            self.answer.line("trade", [taker.id as u64, maker.id as u64, price, traded_qty]);
            let (buyer, seller) = match taker.side {
                Side::Buy => (taker.owner, maker.owner),
                Side::Sell => (maker.owner, taker.owner),
            };
            let value = (price * traded_qty) as i128;
            self.owners[buyer as usize].bought += traded_qty;
            self.owners[buyer as usize].cash -= value;
            self.owners[seller as usize].sold += traded_qty;
            self.owners[seller as usize].cash += value;

            qty -= traded;
            if traded == maker.qty {
                self.remove(slot);
            } else {
                maker.qty -= traded;
                level.qty -= traded_qty;
            }
        }
        qty
    }

    fn rest(&mut self, order: Order) {
        let slot = self.free.pop().unwrap_or(self.orders.len() as Slot);
        if slot as usize == self.orders.len() {
            self.orders.push(order);
        } else {
            self.orders[slot as usize] = order;
        }
        *self.ids.entry(order.id) = slot;
        self.owners[order.owner as usize].orders.append(&mut self.orders, slot);
        let rank = order.side.rank(order.price);
        self.books[order.side as usize].add(rank, &mut self.orders, slot);
    }

    fn remove(&mut self, slot: Slot) {
        let Order { side, price, .. } = self.orders[slot as usize];
        self.books[side as usize].remove(side.rank(price), &mut self.orders, slot);
        self.release(slot);
    }

    /// Forgets an order that is in no level any more.
    fn release(&mut self, slot: Slot) {
        let owner = self.orders[slot as usize].owner;
        self.owners[owner as usize].orders.remove(&mut self.orders, slot);
        self.orders[slot as usize].qty = 0;
        self.free.push(slot);
    }
}

// ---------------------------------------------------------------------------------------------
// Data structures
// ---------------------------------------------------------------------------------------------

/// The ranks that have a level. It finds the next one after any rank.
///
/// It is a tree of nodes with 64 children, and `nodes` has a bit for each child that isn't empty.
/// The leaves are the ranks. The path to a rank is its 32 bits with a 1 before them, of which each
/// step takes 6. Without the last 6 bits it is the path to the node above. That of the root is 0.
#[derive(Default)]
struct RankSet {
    nodes: Table<u32, u64>,
}

impl RankSet {
    /// The path to rank 0. The paths to all nodes are smaller than those to ranks.
    const FIRST_LEAF: u64 = 1 << 32;

    fn insert(&mut self, rank: u32) {
        let mut path = Self::FIRST_LEAF | rank as u64;
        while path > 0 {
            let children = self.nodes.entry((path >> 6) as u32);
            let was_empty = *children == 0;
            *children |= 1 << (path & 63);
            if !was_empty {
                break;
            }
            path >>= 6;
        }
    }

    fn remove(&mut self, rank: u32) {
        let mut path = Self::FIRST_LEAF | rank as u64;
        while path > 0 {
            let node = (path >> 6) as u32;
            let children = self.nodes.entry(node);
            *children &= !(1 << (path & 63));
            if *children != 0 {
                break;
            }
            self.nodes.remove(node);
            path >>= 6;
        }
    }

    fn after(&self, rank: u32) -> Option<u32> {
        let mut path = Self::FIRST_LEAF | rank as u64;
        while path > 0 {
            let later = self.nodes.get((path >> 6) as u32) & (!1 << (path & 63));
            path >>= 6;
            if later != 0 {
                path = path << 6 | later.trailing_zeros() as u64;
                while path < Self::FIRST_LEAF {
                    path = path << 6 | self.nodes.get(path as u32).trailing_zeros() as u64;
                }
                return Some(path as u32);
            }
        }
        None
    }
}

trait Key: Copy + Default + PartialEq {
    /// Only the upper bits are used.
    fn hash(self) -> u64;
}

/// 2^64 divided by the golden ratio, which spreads numbers in a row very evenly.
const HASH_FACTOR: u64 = 0x9e37_79b9_7f4a_7c15;

impl Key for u32 {
    fn hash(self) -> u64 {
        // The factor alone spreads ids in a row without collisions, but puts those with some
        // other distances, such as 121393, all in one place. The upper bits break these up.
        let upper = (self >> 22) as u64;
        (self as u64 ^ upper.wrapping_mul(HASH_FACTOR) >> 32).wrapping_mul(HASH_FACTOR)
    }
}

impl Key for Name {
    fn hash(self) -> u64 {
        let (low, high) = (self.0 as u64, (self.0 >> 64) as u64);
        let mixed = (low ^ high.wrapping_mul(HASH_FACTOR)).wrapping_mul(HASH_FACTOR);
        (mixed ^ mixed >> 32).wrapping_mul(HASH_FACTOR)
    }
}

/// A hash table with linear probing. `V::default()` stands for no value: `get` gives it for a
/// key that isn't there, and an entry that has it is empty.
struct Table<K, V> {
    /// Their number is a power of two, and at least half of them are empty.
    entries: Vec<(K, V)>,
    len: usize,
}

impl<K: Key, V: Copy + Default + PartialEq> Default for Table<K, V> {
    fn default() -> Self {
        Table { entries: vec![Default::default(); 16], len: 0 }
    }
}

impl<K: Key, V: Copy + Default + PartialEq> Table<K, V> {
    fn get(&self, key: K) -> V {
        self.entries[self.find(key)].1
    }

    /// The place of the value of `key`. If there is none yet, the caller must store one there.
    fn entry(&mut self, key: K) -> &mut V {
        let mut at = self.find(key);
        if self.entries[at].1 == V::default() {
            if self.len == self.entries.len() / 2 {
                self.grow();
                at = self.find(key);
            }
            self.entries[at].0 = key;
            self.len += 1;
        }
        &mut self.entries[at].1
    }

    /// Removes a key that is in the table, even if the caller has already cleared its value.
    fn remove(&mut self, key: K) {
        let mask = self.entries.len() - 1;
        let mut hole = self.find(key);
        let mut at = hole;
        loop {
            at = (at + 1) & mask;
            let entry = self.entries[at];
            if entry.1 == V::default() {
                break;
            }
            // The search for an entry must not meet a hole between its home and its place.
            let distance_from_home = at.wrapping_sub(self.home(entry.0)) & mask;
            if distance_from_home >= at.wrapping_sub(hole) & mask {
                self.entries[hole] = entry;
                hole = at;
            }
        }
        self.entries[hole].1 = V::default();
        self.len -= 1;
    }

    /// Where the search for a key begins.
    fn home(&self, key: K) -> usize {
        (key.hash() >> (self.entries.len().leading_zeros() + 1)) as usize
    }

    /// Where a key is, or the empty entry where it belongs.
    fn find(&self, key: K) -> usize {
        let mask = self.entries.len() - 1;
        let mut at = self.home(key);
        while self.entries[at].0 != key && self.entries[at].1 != V::default() {
            at = (at + 1) & mask;
        }
        at
    }

    #[cold]
    #[inline(never)]
    fn grow(&mut self) {
        let larger = vec![Default::default(); self.entries.len() * 4];
        for entry in std::mem::replace(&mut self.entries, larger) {
            if entry.1 != V::default() {
                let at = self.find(entry.0);
                self.entries[at] = entry;
            }
        }
    }
}

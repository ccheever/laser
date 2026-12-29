//! A matching engine: [`run`] reads a text with commands, one on each line, and writes a text
//! with answers. `SPEC.md` says what they mean.
//!
//! The whole text is there from the start, so this takes three passes:
//!
//! 1. [`Reader`] checks each line and makes a [`Command`] of it. Names become numbers, and ids
//!    and prices go into lists of their own.
//! 2. [`number_ids`] and [`rank_prices`] sort these lists, and so find a number for each id and
//!    each price: 0, 1, 2 and so on, the prices in their order.
//! 3. [`Market`] carries out the commands. By now, orders, owners and prices are all indices
//!    into arrays, so that nothing has to be searched for.

use std::slice;

/// Reads `text_len` bytes at `text`, writes the answer to `out` as long as it fits into
/// `out_len` bytes, and returns the length of the whole answer, or `u32::MAX` if it is longer.
///
/// # Safety
///
/// The two buffers must be valid for that many bytes and must not overlap. An empty one may be
/// null.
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
    u32::try_from(answer(text, out)).unwrap_or(u32::MAX)
}

fn answer(text: &[u8], out: &mut [u8]) -> usize {
    let Reader {
        commands,
        ids,
        names,
        prices,
        ..
    } = Reader::read(text);
    let (orders, ids) = number_ids(ids, commands.len());
    let (ranks, prices) = rank_prices(prices, commands.len());
    let mut market = Market::new(&ids, &names.names, &prices, Answer::new(out));
    for ((&command, order), rank) in commands.iter().zip(orders).zip(ranks) {
        market.execute(command, order, rank);
    }
    market.answer.finish()
}

// ------------------------------------------------------------------------------- Commands

/// A line without mistakes, or what is wrong with it. Ids and prices are kept elsewhere, as
/// they get replaced before the command is carried out. An `owner` is the index of a name.
#[derive(Clone, Copy)]
enum Command {
    /// `buy` or `sell`.
    Limit {
        side: Side,
        owner: u32,
        qty: u32,
    },
    Now {
        side: Side,
        owner: u32,
        qty: u32,
    },
    Cancel,
    Change {
        qty: u32,
    },
    Leave {
        owner: u32,
    },
    Best,
    Depth {
        levels: u32,
    },
    Owner {
        owner: u32,
    },
    Refused(Refusal),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Buy,
    Sell,
}

#[derive(Clone, Copy)]
enum Refusal {
    Command,
    Words,
    Number,
    Name,
    Side,
    Zero,
    Used,
    Unknown,
}

impl Side {
    fn other(self) -> Side {
        match self {
            Side::Buy => Side::Sell,
            Side::Sell => Side::Buy,
        }
    }

    /// Whether an order on this side with this limit trades at `price`.
    fn accepts(self, price: u32, limit: u32) -> bool {
        match self {
            Side::Buy => price <= limit,
            Side::Sell => price >= limit,
        }
    }

    /// The limit with which an order on this side trades at any price.
    fn no_limit(self) -> u32 {
        match self {
            Side::Buy => u32::MAX,
            Side::Sell => 0,
        }
    }
}

impl Refusal {
    fn reason(self) -> &'static str {
        match self {
            Refusal::Command => "command ",
            Refusal::Words => "words ",
            Refusal::Number => "number ",
            Refusal::Name => "name ",
            Refusal::Side => "side ",
            Refusal::Zero => "zero ",
            Refusal::Used => "used ",
            Refusal::Unknown => "unknown ",
        }
    }
}

// ---------------------------------------------------------------------------------- Words

/// The last 16 bytes of a word, the last of them highest, with zeros in front of a shorter word.
/// No valid word is longer, so the length is all that is kept of what comes before.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Word {
    bytes: u128,
    len: usize,
}

const BUY: Word = Word::literal("buy");
const SELL: Word = Word::literal("sell");
const NOW: Word = Word::literal("now");
const CANCEL: Word = Word::literal("cancel");
const CHANGE: Word = Word::literal("change");
const LEAVE: Word = Word::literal("leave");
const BEST: Word = Word::literal("best");
const DEPTH: Word = Word::literal("depth");
const OWNER: Word = Word::literal("owner");

impl Word {
    const fn literal(text: &str) -> Word {
        Word::ending(text.as_bytes(), text.len())
    }

    /// The word of `len` bytes at the end of `text`.
    const fn ending(text: &[u8], len: usize) -> Word {
        let bytes = match text.last_chunk() {
            Some(chunk) => u128::from_le_bytes(*chunk),
            None => {
                let mut bytes = 0;
                let mut i = 0;
                while i < text.len() {
                    bytes = bytes >> 8 | (text[i] as u128) << 120;
                    i += 1;
                }
                bytes
            }
        };
        let is_word = match len {
            0 => 0,
            1..16 => u128::MAX << (8 * (16 - len)),
            _ => u128::MAX,
        };
        Word {
            bytes: bytes & is_word,
            len,
        }
    }

    fn number(self) -> Result<u32, Refusal> {
        const fn all(byte: u8) -> u64 {
            u64::from_le_bytes([byte; 8])
        }
        // The top bit of each byte that isn't a digit, exact for the last of them.
        let wrong = |bytes: u64| {
            let digits = bytes ^ all(b'0');
            (digits.wrapping_add(all(0x7f - 9)) | digits) & all(0x80)
        };
        let (first, last) = (self.bytes as u64, (self.bytes >> 64) as u64);
        if self.len <= 8 {
            let digits = wrong(last).leading_zeros() as usize / 8;
            if digits < self.len {
                return Err(Refusal::Number);
            }
            return Ok(from_digits(last & all(0x0f)) as u32);
        }
        let digits = wrong(first).leading_zeros() as usize / 8;
        if self.len > 10 || wrong(last) != 0 || digits < self.len - 8 {
            return Err(Refusal::Number);
        }
        let number = from_digits(first & all(0x0f)) * 100_000_000 + from_digits(last & all(0x0f));
        u32::try_from(number).map_err(|_| Refusal::Number)
    }

    fn quantity(self) -> Result<u32, Refusal> {
        match self.number()? {
            0 => Err(Refusal::Zero),
            qty => Ok(qty),
        }
    }

    fn side(self) -> Result<Side, Refusal> {
        match self {
            BUY => Ok(Side::Buy),
            SELL => Ok(Side::Sell),
            _ => Err(Refusal::Side),
        }
    }

    fn is_name(self) -> bool {
        let is_valid = |byte: &u8| byte.is_ascii_alphanumeric() || *byte == b'_';
        self.len <= 16
            && self.bytes.to_le_bytes()[16 - self.len..]
                .iter()
                .all(is_valid)
    }
}

/// The number that 8 bytes from 0 to 9 stand for, the lowest byte being the first digit.
fn from_digits(digits: u64) -> u64 {
    let pairs = digits.wrapping_mul(10 << 8 | 1) >> 8 & 0x00ff_00ff_00ff_00ff;
    let fours = pairs.wrapping_mul(100 << 16 | 1) >> 16 & 0x0000_ffff_0000_ffff;
    fours.wrapping_mul(10_000 << 32 | 1) >> 32
}

/// Has a bit for each space and each newline.
fn separators(block: &[u8; 64]) -> u64 {
    let mut found = [0; 64];
    for (found, &byte) in found.iter_mut().zip(block) {
        *found = (byte == b' ' || byte == b'\n') as u8;
    }
    let mut bits = 0;
    for (i, eight) in found.as_chunks().0.iter().enumerate() {
        // Gathers the lowest bits of 8 bytes in the highest byte.
        let gathered = u64::from_le_bytes(*eight).wrapping_mul(0x0102_0408_1020_4080) >> 56;
        bits |= gathered << (8 * i);
    }
    bits
}

// ------------------------------------------------------------------------ The first pass

/// One more than the longest command has, so that too many words are noticed.
const WORDS: usize = 6;

struct Reader<'a> {
    text: &'a [u8],
    /// The words of the current line, without those that are too many.
    words: [Word; WORDS],
    count: usize,
    commands: Vec<Command>,
    ids: Vec<Mention>,
    prices: Vec<Mention>,
    names: Names,
}

impl<'a> Reader<'a> {
    fn read(text: &'a [u8]) -> Self {
        let mut reader = Reader {
            text,
            words: [Word::literal(""); WORDS],
            count: 0,
            commands: Vec::new(),
            ids: Vec::new(),
            prices: Vec::new(),
            names: Names::new(),
        };
        let (blocks, rest) = text.as_chunks();
        let mut last_block = [b'\n'; 64];
        last_block[..rest.len()].copy_from_slice(rest);

        let mut start = 0;
        for (i, block) in blocks.iter().chain([&last_block]).enumerate() {
            let mut separators = separators(block);
            while separators != 0 {
                let bit = separators.trailing_zeros() as usize;
                separators &= separators - 1;
                let end = i * 64 + bit;
                if start < end {
                    reader.word(start, end);
                }
                if block[bit] == b'\n' {
                    reader.end_line();
                }
                start = end + 1;
            }
        }
        reader
    }

    fn word(&mut self, start: usize, end: usize) {
        if self.count < WORDS {
            self.words[self.count] = Word::ending(&self.text[..end], end - start);
            self.count += 1;
        }
    }

    fn end_line(&mut self) {
        if self.count > 0 {
            let command = self.command().unwrap_or_else(Command::Refused);
            self.commands.push(command);
            self.count = 0;
        }
    }

    fn command(&mut self) -> Result<Command, Refusal> {
        match self.words[..self.count] {
            [BUY, id, owner, price, qty] => self.limit(Side::Buy, id, owner, price, qty),
            [SELL, id, owner, price, qty] => self.limit(Side::Sell, id, owner, price, qty),
            [NOW, id, owner, side, qty] => {
                let (id, owner) = (id.number()?, self.owner(owner)?);
                let (side, qty) = (side.side()?, qty.quantity()?);
                self.ids.push(self.mention(id));
                Ok(Command::Now { side, owner, qty })
            }
            [CANCEL, id] => {
                self.ids.push(self.mention(id.number()?));
                Ok(Command::Cancel)
            }
            [CHANGE, id, price, qty] => {
                let (id, price, qty) = (id.number()?, price.number()?, qty.quantity()?);
                self.ids.push(self.mention(id));
                self.prices.push(self.mention(price));
                Ok(Command::Change { qty })
            }
            [LEAVE, name] => Ok(Command::Leave {
                owner: self.owner(name)?,
            }),
            [BEST] => Ok(Command::Best),
            [DEPTH, levels] => Ok(Command::Depth {
                levels: levels.number()?,
            }),
            [OWNER, name] => Ok(Command::Owner {
                owner: self.owner(name)?,
            }),
            [
                BUY | SELL | NOW | CANCEL | CHANGE | LEAVE | BEST | DEPTH | OWNER,
                ..,
            ] => Err(Refusal::Words),
            _ => Err(Refusal::Command),
        }
    }

    fn limit(
        &mut self,
        side: Side,
        id: Word,
        owner: Word,
        price: Word,
        qty: Word,
    ) -> Result<Command, Refusal> {
        let (id, owner) = (id.number()?, self.owner(owner)?);
        let (price, qty) = (price.number()?, qty.quantity()?);
        self.ids.push(self.mention(id));
        self.prices.push(self.mention(price));
        Ok(Command::Limit { side, owner, qty })
    }

    /// A number in the current line.
    fn mention(&self, number: u32) -> Mention {
        Mention::new(number, self.commands.len())
    }

    /// The index of a name. It does no harm that this also counts names without any order.
    fn owner(&mut self, word: Word) -> Result<u32, Refusal> {
        // A word with a zero byte in front looks like a shorter one. Apart from that, a word
        // that is known already needs no other check.
        if word.bytes.trailing_zeros() as usize / 8 + word.len != 16 {
            return Err(Refusal::Name);
        }
        match self.names.find(word.bytes) {
            Some(owner) => Ok(owner),
            None if word.is_name() => Ok(self.names.add(word.bytes)),
            None => Err(Refusal::Name),
        }
    }
}

/// All names, each with the bytes of its `Word`. This is a hash table with linear probing, at
/// most half full.
struct Names {
    names: Vec<u128>,
    /// A name and its index plus 1, or 0 where the slot is free. Their count is a power of 2.
    slots: Vec<(u128, u32)>,
}

impl Names {
    fn new() -> Self {
        Names {
            names: Vec::new(),
            slots: vec![(0, 0); 64],
        }
    }

    /// The slot with this name, or the free one where it belongs.
    fn slot(&self, name: u128) -> usize {
        let low = name as u64 ^ 0x9e37_79b9_7f4a_7c15;
        let high = (name >> 64) as u64 ^ 0xd6e8_feb8_6659_fd93;
        let product = low as u128 * high as u128;
        let hash = product as usize ^ (product >> 64) as usize;

        let mask = self.slots.len() - 1;
        let mut slot = hash & mask;
        while self.slots[slot].1 != 0 && self.slots[slot].0 != name {
            slot = (slot + 1) & mask;
        }
        slot
    }

    fn find(&self, name: u128) -> Option<u32> {
        self.slots[self.slot(name)].1.checked_sub(1)
    }

    /// Adds a name that isn't there yet, and returns its index.
    fn add(&mut self, name: u128) -> u32 {
        if self.names.len() * 2 == self.slots.len() {
            let doubled = vec![(0, 0); self.slots.len() * 2];
            for (name, number) in std::mem::replace(&mut self.slots, doubled) {
                if number != 0 {
                    let slot = self.slot(name);
                    self.slots[slot] = (name, number);
                }
            }
        }
        let slot = self.slot(name);
        self.names.push(name);
        let number = self.names.len() as u32;
        self.slots[slot] = (name, number);
        number - 1
    }
}

// ----------------------------------------------------------------------- The second pass

/// A number in the text, and the index of the command in which it is.
#[derive(Clone, Copy)]
struct Mention(u64);

impl Mention {
    /// There are fewer than 2^31 commands, as there are at most that many bytes.
    fn new(number: u32, command: usize) -> Self {
        Mention((number as u64) << 32 | command as u64)
    }

    fn number(self) -> u32 {
        (self.0 >> 32) as u32
    }

    fn command(self) -> usize {
        self.0 as u32 as usize
    }
}

/// Counts the ids from 0, in the order in which they first come. Returns this count for each
/// command, 0 for one without an id, and the ids in this order.
fn number_ids(mut mentions: Vec<Mention>, commands: usize) -> (Vec<u32>, Vec<u32>) {
    sort_by_number(&mut mentions);
    let same_id = |a: &Mention, b: &Mention| a.number() == b.number();

    // This is 1 where a new id comes, and then the sum of all in front of it.
    let mut orders = vec![0; commands];
    for group in mentions.chunk_by(same_id) {
        orders[group[0].command()] = 1;
    }
    let mut count = 0;
    for order in &mut orders {
        count += std::mem::replace(order, count);
    }

    let mut ids = vec![0; count as usize];
    for group in mentions.chunk_by(same_id) {
        let order = orders[group[0].command()];
        ids[order as usize] = group[0].number();
        for mention in group {
            orders[mention.command()] = order;
        }
    }
    (orders, ids)
}

/// Ranks the prices from 0. Returns the rank for each command, 0 for one without a price, and
/// the prices by rank.
fn rank_prices(mut mentions: Vec<Mention>, commands: usize) -> (Vec<u32>, Vec<u32>) {
    sort_by_number(&mut mentions);
    let mut ranks = vec![0; commands];
    let mut prices = Vec::new();
    for mention in mentions {
        if prices.last() != Some(&mention.number()) {
            prices.push(mention.number());
        }
        ranks[mention.command()] = prices.len() as u32 - 1;
    }
    (ranks, prices)
}

/// A radix sort, starting with the lowest digit.
fn sort_by_number(items: &mut Vec<Mention>) {
    const DIGITS: usize = 3;
    const BITS: usize = 11;
    let digit = |item: Mention, i: usize| (item.number() >> (i * BITS)) as usize % (1 << BITS);

    let mut counts = [[0u32; 1 << BITS]; DIGITS];
    for &item in items.iter() {
        for (i, counts) in counts.iter_mut().enumerate() {
            counts[digit(item, i)] += 1;
        }
    }
    let mut sorted = vec![Mention(0); items.len()];
    for (i, counts) in counts.iter_mut().enumerate() {
        if counts.iter().any(|&count| count as usize == items.len()) {
            continue; // All have the same digit here.
        }
        let mut start = 0;
        for count in counts.iter_mut() {
            start += std::mem::replace(count, start);
        }
        for &item in items.iter() {
            let place = &mut counts[digit(item, i)];
            sorted[*place as usize] = item;
            *place += 1;
        }
        std::mem::swap(items, &mut sorted);
    }
}

// ------------------------------------------------------------------------ The third pass

/// An `order` in here is an index into `orders`, and a `price` one into `levels`.
struct Market<'a> {
    /// One for each id in the text, whether there was such an order yet or not.
    orders: Vec<Order>,
    owners: Vec<Owner>,
    /// One for each price. As buyers and sellers never rest at the same price, they share them.
    levels: Vec<Level>,
    /// By side, the prices at which orders rest.
    prices: [PriceSet; 2],
    answer: Answer<'a>,
}

#[derive(Clone, Copy)]
struct Order {
    id: u32,
    /// `NONE` as long as there was no such order.
    owner: u32,
    price: u32,
    /// What is left of it, 0 if it doesn't rest.
    qty: u32,
    links: [Links; 2],
}

struct Owner {
    name: u128,
    bought: u64,
    sold: u64,
    cash: i128,
    /// Those that rest, in the order in which they were accepted.
    orders: List<BY_OWNER>,
}

struct Level {
    price: u32,
    /// The side of the orders that rest here, if there are any.
    side: Side,
    qty: u64,
    orders: List<BY_PRICE>,
}

impl<'a> Market<'a> {
    fn new(ids: &[u32], names: &[u128], prices: &[u32], answer: Answer<'a>) -> Self {
        let order = |&id| Order {
            id,
            owner: NONE,
            price: 0,
            qty: 0,
            links: [UNLINKED; 2],
        };
        let level = |&price| Level {
            price,
            side: Side::Buy,
            qty: 0,
            orders: List::new(),
        };
        let owner = |&name| Owner {
            name,
            bought: 0,
            sold: 0,
            cash: 0,
            orders: List::new(),
        };
        Market {
            orders: ids.iter().map(order).collect(),
            owners: names.iter().map(owner).collect(),
            levels: prices.iter().map(level).collect(),
            prices: [Side::Buy, Side::Sell].map(|side| PriceSet::new(side, prices.len())),
            answer,
        }
    }

    /// Carries out a command. What it doesn't have of `order` and `price` can be anything.
    fn execute(&mut self, command: Command, order: u32, price: u32) {
        match command {
            Command::Limit { .. } | Command::Now { .. } if self.is_used(order) => {
                self.refuse(Refusal::Used)
            }
            Command::Cancel | Command::Change { .. } if !self.rests(order) => {
                self.refuse(Refusal::Unknown)
            }
            Command::Limit { side, owner, qty } => {
                self.accept(order, owner);
                let left = self.trade(order, side, price, qty);
                if left > 0 {
                    self.enqueue(order, side, price, left);
                    self.owners[owner as usize]
                        .orders
                        .push(&mut self.orders, order);
                }
            }
            Command::Now { side, owner, qty } => {
                self.accept(order, owner);
                let left = self.trade(order, side, side.no_limit(), qty);
                if left > 0 {
                    self.answer
                        .line("unfilled ", [self.orders[order as usize].id, left]);
                }
            }
            Command::Cancel => self.cancel(order),
            Command::Change { qty } => self.change(order, price, qty),
            Command::Leave { owner } => self.leave(owner),
            Command::Best => self.show_best(),
            Command::Depth { levels } => self.show_depth(levels),
            Command::Owner { owner } => self.show_owner(owner),
            Command::Refused(refusal) => self.refuse(refusal),
        }
    }

    fn refuse(&mut self, refusal: Refusal) {
        self.answer.text("error ").text(refusal.reason()).end();
    }

    fn is_used(&self, order: u32) -> bool {
        self.orders[order as usize].owner != NONE
    }

    fn rests(&self, order: u32) -> bool {
        self.orders[order as usize].qty > 0
    }

    fn accept(&mut self, order: u32, owner: u32) {
        let order = &mut self.orders[order as usize];
        order.owner = owner;
        self.answer.line("ok ", [order.id]);
    }

    /// Trades with resting orders up to `limit`, and returns the quantity that is left.
    fn trade(&mut self, order: u32, side: Side, limit: u32, qty: u32) -> u32 {
        let Order { id, owner, .. } = self.orders[order as usize];
        let mut left = qty;
        while left > 0 {
            let Some(price) = self.prices[side.other() as usize].best() else {
                break;
            };
            if !side.accepts(price, limit) {
                break;
            }
            let level = &mut self.levels[price as usize];
            let first = level.orders.first;
            let resting = &mut self.orders[first as usize];
            if resting.owner == owner {
                self.cancel(first);
                continue;
            }

            let traded = left.min(resting.qty);
            self.answer
                .line("trade ", [id, resting.id, level.price, traded]);
            left -= traded;
            resting.qty -= traded;
            level.qty -= traded as u64;
            let cash = level.price as u64 * traded as u64;
            self.owners[resting.owner as usize].settle(side.other(), traded, cash);
            self.owners[owner as usize].settle(side, traded, cash);
            if resting.qty == 0 {
                self.dequeue(first);
                self.disown(first);
            }
        }
        left
    }

    /// Cancels an order that rests.
    fn cancel(&mut self, order: u32) {
        let Order { id, qty, .. } = self.orders[order as usize];
        self.answer.line("cancelled ", [id, qty]);
        self.dequeue(order);
        self.disown(order);
    }

    /// Changes an order that rests.
    fn change(&mut self, order: u32, price: u32, qty: u32) {
        let old = self.orders[order as usize];
        self.answer.line("changed ", [old.id]);
        let level = &mut self.levels[old.price as usize];
        if price == old.price && qty <= old.qty {
            level.qty -= (old.qty - qty) as u64;
            self.orders[order as usize].qty = qty;
            return;
        }
        let side = level.side;
        self.dequeue(order);
        let left = self.trade(order, side, price, qty);
        if left > 0 {
            self.enqueue(order, side, price, left);
        } else {
            self.disown(order);
        }
    }

    fn leave(&mut self, owner: u32) {
        let Owner {
            name,
            orders: List { count, .. },
            ..
        } = self.owners[owner as usize];
        for _ in 0..count {
            self.cancel(self.owners[owner as usize].orders.first);
        }
        self.answer
            .text("left ")
            .name(name)
            .number(count as u64)
            .end();
    }

    fn show_best(&mut self) {
        self.answer.text("best ");
        for side in [Side::Buy, Side::Sell] {
            match self.prices[side as usize].best() {
                Some(price) => {
                    let level = &self.levels[price as usize];
                    self.answer.number(level.price as u64).number(level.qty)
                }
                None => self.answer.text("- - "),
            };
        }
        self.answer.end();
    }

    fn show_depth(&mut self, count: u32) {
        for (side, letter) in [(Side::Buy, "B "), (Side::Sell, "S ")] {
            let mut next = self.prices[side as usize].best();
            for _ in 0..count {
                let Some(price) = next else { break };
                let Level {
                    price: shown,
                    qty,
                    ref orders,
                    ..
                } = self.levels[price as usize];
                self.answer.text(letter).number(shown as u64).number(qty);
                self.answer.number(orders.count as u64).end();
                next = self.prices[side as usize].after(price);
            }
        }
        self.answer.text("end ").end();
    }

    fn show_owner(&mut self, owner: u32) {
        let owner = &self.owners[owner as usize];
        self.answer
            .text("owner ")
            .name(owner.name)
            .number(owner.orders.count as u64);
        self.answer
            .number(owner.bought)
            .number(owner.sold)
            .signed(owner.cash)
            .end();
    }

    /// Puts an order behind all others at this price.
    fn enqueue(&mut self, order: u32, side: Side, price: u32, qty: u32) {
        let resting = &mut self.orders[order as usize];
        (resting.price, resting.qty) = (price, qty);
        let level = &mut self.levels[price as usize];
        level.qty += qty as u64;
        level.orders.push(&mut self.orders, order);
        if level.orders.count == 1 {
            level.side = side;
            self.prices[side as usize].insert(price);
        }
    }

    /// Takes an order away from its price. It doesn't rest any more.
    fn dequeue(&mut self, order: u32) {
        let Order {
            price, ref mut qty, ..
        } = self.orders[order as usize];
        let level = &mut self.levels[price as usize];
        level.qty -= std::mem::take(qty) as u64;
        level.orders.remove(&mut self.orders, order);
        if level.orders.count == 0 {
            let side = level.side;
            self.prices[side as usize].remove(price);
        }
    }

    /// Takes an order away from its owner.
    fn disown(&mut self, order: u32) {
        let owner = self.orders[order as usize].owner;
        self.owners[owner as usize]
            .orders
            .remove(&mut self.orders, order);
    }
}

impl Owner {
    fn settle(&mut self, side: Side, qty: u32, cash: u64) {
        match side {
            Side::Buy => {
                self.bought += qty as u64;
                self.cash -= cash as i128;
            }
            Side::Sell => {
                self.sold += qty as u64;
                self.cash += cash as i128;
            }
        }
    }
}

// ----------------------------------------------------------------------- Lists of orders

/// Which of the links of an order belong to a list.
const BY_PRICE: usize = 0;
const BY_OWNER: usize = 1;

const NONE: u32 = u32::MAX;
const UNLINKED: Links = Links {
    before: NONE,
    after: NONE,
};

#[derive(Clone, Copy)]
struct Links {
    before: u32,
    after: u32,
}

/// A doubly linked list, with the links in the orders themselves.
#[derive(Clone, Copy)]
struct List<const BY: usize> {
    first: u32,
    last: u32,
    count: u32,
}

impl<const BY: usize> List<BY> {
    fn new() -> Self {
        List {
            first: NONE,
            last: NONE,
            count: 0,
        }
    }

    fn push(&mut self, orders: &mut [Order], order: u32) {
        orders[order as usize].links[BY] = Links {
            before: self.last,
            after: NONE,
        };
        match self.last {
            NONE => self.first = order,
            last => orders[last as usize].links[BY].after = order,
        }
        self.last = order;
        self.count += 1;
    }

    fn remove(&mut self, orders: &mut [Order], order: u32) {
        let Links { before, after } = orders[order as usize].links[BY];
        match before {
            NONE => self.first = after,
            before => orders[before as usize].links[BY].after = after,
        }
        match after {
            NONE => self.last = before,
            after => orders[after as usize].links[BY].before = before,
        }
        self.count -= 1;
    }
}

// ------------------------------------------------------------------------ Sets of prices

/// The prices at which orders of one side rest, as a set of bits, the best price first. Each
/// tier has one bit for each word of the tier below, set if that word isn't 0. The last tier is
/// a single word.
struct PriceSet {
    side: Side,
    len: usize,
    tiers: Vec<Vec<u64>>,
}

impl PriceSet {
    /// An empty set for prices below `len`.
    fn new(side: Side, len: usize) -> Self {
        let mut tiers = Vec::new();
        let mut words = len;
        loop {
            words = words.div_ceil(64).max(1);
            tiers.push(vec![0; words]);
            if words == 1 {
                return PriceSet { side, len, tiers };
            }
        }
    }

    /// The bit for a price, and also the price for a bit.
    fn mirror(&self, price: usize) -> usize {
        match self.side {
            Side::Buy => self.len - 1 - price,
            Side::Sell => price,
        }
    }

    fn insert(&mut self, price: u32) {
        let mut at = self.mirror(price as usize);
        for tier in &mut self.tiers {
            let word = &mut tier[at / 64];
            let was_empty = *word == 0;
            *word |= 1 << (at % 64);
            if !was_empty {
                break;
            }
            at /= 64;
        }
    }

    fn remove(&mut self, price: u32) {
        let mut at = self.mirror(price as usize);
        for tier in &mut self.tiers {
            let word = &mut tier[at / 64];
            *word &= !(1 << (at % 64));
            if *word != 0 {
                break;
            }
            at /= 64;
        }
    }

    fn best(&self) -> Option<u32> {
        let is_empty = self.tiers.last().is_none_or(|top| top[0] == 0);
        if is_empty {
            None
        } else {
            Some(self.first_below(self.tiers.len(), 0))
        }
    }

    /// The best price that is worse than this one.
    fn after(&self, price: u32) -> Option<u32> {
        let mut at = self.mirror(price as usize);
        for (height, tier) in self.tiers.iter().enumerate() {
            let later = tier[at / 64] & (u64::MAX << (at % 64) << 1);
            if later != 0 {
                let bit = later.trailing_zeros() as usize;
                return Some(self.first_below(height, at / 64 * 64 + bit));
            }
            at /= 64;
        }
        None
    }

    /// The best price among those for which bit `at` of the tier `height` stands.
    fn first_below(&self, height: usize, mut at: usize) -> u32 {
        for tier in self.tiers[..height].iter().rev() {
            at = at * 64 + tier[at].trailing_zeros() as usize;
        }
        self.mirror(at) as u32
    }
}

// --------------------------------------------------------------------------- The answers

/// Writes lines of words. They gather in a buffer that has room for any line, so that only
/// whole blocks need a look at how much fits into `out`.
struct Answer<'a> {
    out: &'a mut [u8],
    /// The length of all that has left the buffer, whether it fitted or not.
    flushed: usize,
    buffer: [u8; BUFFER],
    len: usize,
}

const BUFFER: usize = 1 << 14;

/// More than any line has: the longest is that of `owner`, with less than 128 bytes.
const LINE: usize = 256;

/// The 8 decimal digits of a number below 100000000, the first one in the lowest byte.
fn to_digits(number: u32) -> u64 {
    // Splits each part in two, all at once. The multiplications divide by 100 and by 10.
    let fours = (number / 10_000) as u64 | ((number % 10_000) as u64) << 32;
    let hundreds = (fours * 10_486) >> 20 & 0x0000_007f_0000_007f;
    let pairs = hundreds | (fours - hundreds * 100) << 16;
    let tens = (pairs * 103) >> 10 & 0x000f_000f_000f_000f;
    tens | (pairs - tens * 10) << 8
}

impl<'a> Answer<'a> {
    fn new(out: &'a mut [u8]) -> Self {
        Answer {
            out,
            flushed: 0,
            buffer: [0; BUFFER],
            len: 0,
        }
    }

    /// Writes a whole line, `text` with a space at its end and then numbers.
    #[inline(always)]
    fn line<const N: usize>(&mut self, text: &str, numbers: [u32; N]) {
        let mut at = put(&mut self.buffer, self.len, text.as_bytes(), text.len());
        for number in numbers {
            at = put_number(&mut self.buffer, at, number as u64);
        }
        self.len = at;
        self.end();
    }

    /// Ends a line, with a newline in place of the last space.
    fn end(&mut self) {
        self.buffer[self.len - 1] = b'\n';
        if self.len > BUFFER - LINE {
            self.flush();
        }
    }

    /// Writes something that ends with a space, as do all of the next ones.
    #[inline(always)]
    fn text(&mut self, text: &str) -> &mut Self {
        self.len = put(&mut self.buffer, self.len, text.as_bytes(), text.len());
        self
    }

    fn name(&mut self, name: u128) -> &mut Self {
        let empty = name.trailing_zeros() / 8;
        let bytes = (name >> (8 * empty)).to_le_bytes();
        self.len = put(&mut self.buffer, self.len, &bytes, 16 - empty as usize);
        self.text(" ")
    }

    fn number(&mut self, number: u64) -> &mut Self {
        self.len = put_number(&mut self.buffer, self.len, number);
        self
    }

    fn signed(&mut self, number: i128) -> &mut Self {
        if number < 0 {
            self.len = put(&mut self.buffer, self.len, b"-", 1);
        }
        self.len = put_digits(&mut self.buffer, self.len, number.unsigned_abs());
        self.text(" ")
    }

    fn flush(&mut self) {
        if let Some(rest) = self.out.get_mut(self.flushed..) {
            let len = self.len.min(rest.len());
            rest[..len].copy_from_slice(&self.buffer[..len]);
        }
        self.flushed += self.len;
        self.len = 0;
    }

    /// The length of the whole answer.
    fn finish(mut self) -> usize {
        self.flush();
        self.flushed
    }
}

// Each of these writes into `buffer` at `at`, and returns the end of what it wrote.

/// Writes `bytes`, of which only the first `len` count and the others will be overwritten: to
/// copy a fixed number of bytes is faster.
#[inline(always)]
fn put(buffer: &mut [u8; BUFFER], at: usize, bytes: &[u8], len: usize) -> usize {
    buffer[at..at + bytes.len()].copy_from_slice(bytes);
    at + len
}

/// Writes a number and a space.
#[inline(always)]
fn put_number(buffer: &mut [u8; BUFFER], at: usize, number: u64) -> usize {
    let end = if number < 100_000_000 {
        put_first_digits(buffer, at, number as u32)
    } else {
        put_digits(buffer, at, number as u128)
    };
    put(buffer, end, b" ", 1)
}

fn put_digits(buffer: &mut [u8; BUFFER], at: usize, number: u128) -> usize {
    const SPLIT: u64 = 100_000_000;
    let (high, low) = match u64::try_from(number) {
        Ok(number) if number < SPLIT => return put_first_digits(buffer, at, number as u32),
        Ok(number) => ((number / SPLIT) as u128, number % SPLIT),
        Err(_) => (number / SPLIT as u128, (number % SPLIT as u128) as u64),
    };
    let at = put_digits(buffer, at, high);
    put(
        buffer,
        at,
        &(to_digits(low as u32) | ZEROS).to_le_bytes(),
        8,
    )
}

const ZEROS: u64 = u64::from_le_bytes(*b"00000000");

/// Writes a number below 100000000.
#[inline(always)]
fn put_first_digits(buffer: &mut [u8; BUFFER], at: usize, number: u32) -> usize {
    let digits = to_digits(number);
    let leading_zeros = (digits | 1 << 56).trailing_zeros() as usize / 8;
    let shown = (digits | ZEROS) >> (8 * leading_zeros);
    put(buffer, at, &shown.to_le_bytes(), 8 - leading_zeros)
}

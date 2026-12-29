//! A matching engine as one C function. `SPEC.md` has the rules, `NOTES.md` the decisions.
//!
//! From the top: `run`, the commands, the market, and then what it is made of: `Ladder` has the
//! prices of one side in order, `Index` is a hash table, `Reader` and `Word` take the text apart,
//! and `Answer` writes lines.
//!
//! Orders, owners and levels lie in vectors and refer to each other by their positions there.

use std::{array, hint, iter, mem, slice};

/// How many commands are read before they are carried out.
const BATCH: usize = 32;

/// # Safety
/// `text` must be readable for `text_len` bytes and `out` writable for `out_len`, without overlap.
#[no_mangle]
pub unsafe extern "C" fn run(text: *const u8, text_len: u32, out: *mut u8, out_len: u32) -> u32 {
    let text = if text_len == 0 { &[] } else { slice::from_raw_parts(text, text_len as usize) };
    let out = if out_len == 0 { &mut [] } else { slice::from_raw_parts_mut(out, out_len as usize) };
    let mut reader = Reader::new(text);
    let mut market = Market::new(text.len(), Answer::new(out));
    let mut batch = Vec::with_capacity(BATCH);
    loop {
        batch.extend(iter::from_fn(|| reader.next_line()).take(BATCH).map(|line| parse(&line)));
        if batch.is_empty() {
            return market.answer.finish();
        }
        market.look_ahead(&batch);
        for command in batch.drain(..) {
            if let Err(Refusal(reason)) = command.and_then(|command| market.execute(command)) {
                market.answer.word("error").word(reason).end_line();
            }
        }
    }
}

struct Refusal(&'static str);

enum Command {
    Place(NewOrder),
    Cancel { id: u32 },
    Change { id: u32, price: u32, quantity: u32 },
    Leave { owner: Name },
    Best,
    Depth { count: u32 },
    Owner { name: Name },
}

struct NewOrder {
    id: u32,
    owner: Name,
    side: Side,
    limit: u32,
    quantity: u32,
    /// Whether it stays in the market with what is left.
    rests: bool,
}

/// Finds everything that is wrong with a line whatever the state of the market is.
fn parse(line: &Line) -> Result<Command, Refusal> {
    let [command, a, b, c, d] = &line.words;
    let expect = |count: usize| if line.count == count { Ok(()) } else { Err(Refusal("words")) };
    Ok(match *command {
        BUY | SELL => {
            expect(5)?;
            let (id, owner, side, limit) = (a.number()?, b.name()?, command.side()?, c.number()?);
            Command::Place(NewOrder {
                id,
                owner,
                side,
                limit,
                quantity: d.quantity()?,
                rests: true,
            })
        }
        NOW => {
            expect(5)?;
            let (id, owner, side) = (a.number()?, b.name()?, c.side()?);
            let limit = side.any_price();
            Command::Place(NewOrder {
                id,
                owner,
                side,
                limit,
                quantity: d.quantity()?,
                rests: false,
            })
        }
        CANCEL => {
            expect(2)?;
            Command::Cancel { id: a.number()? }
        }
        CHANGE => {
            expect(4)?;
            Command::Change { id: a.number()?, price: b.number()?, quantity: c.quantity()? }
        }
        LEAVE => {
            expect(2)?;
            Command::Leave { owner: a.name()? }
        }
        BEST => {
            expect(1)?;
            Command::Best
        }
        DEPTH => {
            expect(2)?;
            Command::Depth { count: a.number()? }
        }
        OWNER => {
            expect(2)?;
            Command::Owner { name: a.name()? }
        }
        _ => return Err(Refusal("command")),
    })
}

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

    /// Whether an order with this limit may trade at a price of the other side.
    fn accepts(self, limit: u32, price: u32) -> bool {
        match self {
            Side::Buy => price <= limit,
            Side::Sell => price >= limit,
        }
    }

    /// The limit that accepts every price.
    fn any_price(self) -> u32 {
        match self {
            Side::Buy => u32::MAX,
            Side::Sell => 0,
        }
    }

    /// Turns prices into numbers of which the higher one is always the better one.
    fn rank(self, price: u32) -> u32 {
        match self {
            Side::Buy => price,
            Side::Sell => !price,
        }
    }
}

/// In place of a position in `Market::orders`.
const NONE: u32 = u32::MAX;

/// An accepted order. It is kept for good, since its id may never be used again.
struct Order {
    id: u32,
    owner: u32,
    /// What it still has, or 0 if it doesn't rest.
    quantity: u32,
    level: u32,
    /// Its neighbours in the queue of the level.
    ahead: u32,
    behind: u32,
    /// The order of the same owner that came to rest before this one.
    older: u32,
}

/// All orders that rest with the same side and price, as a queue.
///
/// An empty level stays in its ladder until it would be the best one there or `depth` comes across
/// it. So a cancelled order needn't search the ladder, and a new one at this price finds it there.
struct Level {
    side: Side,
    price: u32,
    quantity: u64,
    orders: u32,
    first: u32,
    last: u32,
}

struct Owner {
    name: Name,
    resting: u32,
    /// The start of a chain by `Order::older`. It has all resting orders of the owner, but also
    /// those that don't rest any more, until the next `leave`.
    newest: u32,
    bought: u64,
    sold: u64,
    cash: i128,
}

struct Market<'a> {
    answer: Answer<'a>,
    orders: Vec<Order>,
    order_by_id: Index,
    owners: Vec<Owner>,
    owner_by_name: Index,
    levels: Vec<Level>,
    /// Positions in `levels` that can be used again.
    free_levels: Vec<u32>,
    /// One for each `Side`. The best level there is never empty.
    ladders: [Ladder; 2],
    /// Under the last digits of a price, the level where an order was last put at such a price.
    /// Mostly this saves the search in the ladder.
    recent_levels: Vec<u32>,
}

impl<'a> Market<'a> {
    const RECENT_LEVELS: usize = 4096;

    fn new(text_len: usize, answer: Answer<'a>) -> Self {
        // A guess that is right for most texts. With more orders, everything grows.
        let orders = text_len / 16;
        Market {
            answer,
            orders: Vec::with_capacity(orders),
            order_by_id: Index::with_capacity(orders),
            owners: Vec::new(),
            owner_by_name: Index::with_capacity(0),
            levels: Vec::new(),
            free_levels: Vec::new(),
            ladders: [Ladder::new(), Ladder::new()],
            recent_levels: vec![0; Self::RECENT_LEVELS],
        }
    }

    /// Reads what the commands will need, only to have it in the cache. In a big market most time
    /// goes into waiting for memory, and here the processor can wait for many places at once.
    fn look_ahead(&self, commands: &[Result<Command, Refusal>]) {
        let mut sum = 0;
        for command in commands.iter().flatten() {
            match command {
                Command::Place(new) => {
                    sum ^= self.order_by_id.guess(new.id) as u32;
                    let owner = self.owners.get(self.owner_by_name.guess(new.owner.hash()));
                    sum ^= owner.map_or(0, |owner| owner.resting);
                    if new.rests {
                        sum ^= self.ladders[new.side as usize].look_ahead(new.side.rank(new.limit));
                    }
                }
                Command::Cancel { id } | Command::Change { id, .. } => {
                    if let Some(order) = self.orders.get(self.order_by_id.guess(*id)) {
                        for neighbour in [order.ahead, order.behind] {
                            sum ^= self.orders.get(neighbour as usize).map_or(0, |order| order.id);
                        }
                        sum ^=
                            self.levels.get(order.level as usize).map_or(0, |level| level.orders);
                        sum ^= self.owners[order.owner as usize].resting;
                    }
                }
                _ => {}
            }
        }
        hint::black_box(sum);
    }

    fn execute(&mut self, command: Command) -> Result<(), Refusal> {
        match command {
            Command::Place(new) => self.place(new)?,
            Command::Cancel { id } => {
                let order = self.find_resting(id)?;
                self.cancel(order);
            }
            Command::Change { id, price, quantity } => self.change(id, price, quantity)?,
            Command::Leave { owner } => self.leave(owner),
            Command::Best => self.best(),
            Command::Depth { count } => self.depth(count),
            Command::Owner { name } => self.owner(name),
        }
        Ok(())
    }

    fn place(&mut self, new: NewOrder) -> Result<(), Refusal> {
        let at = self.orders.len() as u32;
        if self.order_by_id.find_or_insert(new.id, at, |_| true).is_some() {
            return Err(Refusal("used"));
        }
        self.answer.word("ok").number(new.id).end_line();
        let owner = self.find_or_add_owner(new.owner);
        let left = self.trade(new.id, owner, new.side, new.limit, new.quantity);
        self.orders.push(Order {
            id: new.id,
            owner,
            quantity: 0,
            level: NONE,
            ahead: NONE,
            behind: NONE,
            older: NONE,
        });
        if left > 0 && new.rests {
            self.enqueue(at, new.side, new.limit, left);
            let owner = &mut self.owners[owner as usize];
            owner.resting += 1;
            self.orders[at as usize].older = mem::replace(&mut owner.newest, at);
        } else if left > 0 {
            self.answer.word("unfilled").number(new.id).number(left).end_line();
        }
        Ok(())
    }

    fn change(&mut self, id: u32, price: u32, quantity: u32) -> Result<(), Refusal> {
        let at = self.find_resting(id)?;
        self.answer.word("changed").number(id).end_line();
        let order = &mut self.orders[at as usize];
        let level = &mut self.levels[order.level as usize];
        if price == level.price && quantity <= order.quantity {
            level.quantity -= u64::from(order.quantity - quantity);
            order.quantity = quantity;
            return Ok(());
        }
        let (side, owner) = (level.side, order.owner);
        self.dequeue(at);
        let left = self.trade(id, owner, side, price, quantity);
        if left > 0 {
            self.enqueue(at, side, price, left);
        } else {
            self.owners[owner as usize].resting -= 1;
        }
        Ok(())
    }

    fn leave(&mut self, name: Name) {
        let mut resting = Vec::new();
        if let Some(owner) = self.find_owner(name) {
            let mut next = mem::replace(&mut self.owners[owner as usize].newest, NONE);
            while next != NONE {
                let order = &self.orders[next as usize];
                if order.quantity > 0 {
                    resting.push(next);
                }
                next = order.older;
            }
        }
        for &order in resting.iter().rev() {
            self.cancel(order);
        }
        self.answer.word("left").name(name).number(resting.len() as u64).end_line();
    }

    fn best(&mut self) {
        self.answer.word("best");
        for ladder in &self.ladders {
            if let Some(level) = ladder.best() {
                let level = &self.levels[level as usize];
                self.answer.number(level.price).number(level.quantity);
            } else {
                self.answer.word("-").word("-");
            }
        }
        self.answer.end_line();
    }

    fn depth(&mut self, count: u32) {
        let mut empty = Vec::new();
        for (letter, ladder) in ["B", "S"].into_iter().zip(&self.ladders) {
            let mut left = count;
            for at in ladder.best_first() {
                if left == 0 {
                    break;
                }
                let level = &self.levels[at as usize];
                if level.orders == 0 {
                    empty.push(at);
                    continue;
                }
                self.answer.word(letter).number(level.price).number(level.quantity);
                self.answer.number(level.orders).end_line();
                left -= 1;
            }
        }
        self.answer.word("end").end_line();
        for at in empty {
            let level = &self.levels[at as usize];
            self.ladders[level.side as usize].remove(level.side.rank(level.price));
            self.free_levels.push(at);
        }
    }

    fn owner(&mut self, name: Name) {
        let (resting, bought, sold, cash) = match self.find_owner(name) {
            Some(owner) => {
                let owner = &self.owners[owner as usize];
                (owner.resting, owner.bought, owner.sold, owner.cash)
            }
            None => (0, 0, 0, 0),
        };
        self.answer.word("owner").name(name).number(resting);
        self.answer.number(bought).number(sold).signed(cash).end_line();
    }

    /// Trades a new or changed order with the other side as long as its limit allows, and gives
    /// the quantity that is left.
    fn trade(&mut self, id: u32, owner: u32, side: Side, limit: u32, quantity: u32) -> u32 {
        let mut left = quantity;
        while left > 0 {
            let Some(level) = self.ladders[side.other() as usize].best() else { break };
            let level = &mut self.levels[level as usize];
            let price = level.price;
            if !side.accepts(limit, price) {
                break;
            }
            let at = level.first;
            let resting = &mut self.orders[at as usize];
            if resting.owner == owner {
                self.cancel(at);
                continue;
            }
            let traded = left.min(resting.quantity);
            left -= traded;
            self.answer.word("trade").number(id).number(resting.id);
            self.answer.number(price).number(traded).end_line();
            let (buyer, seller) = match side {
                Side::Buy => (owner, resting.owner),
                Side::Sell => (resting.owner, owner),
            };
            if traded == resting.quantity {
                self.remove(at);
            } else {
                resting.quantity -= traded;
                level.quantity -= u64::from(traded);
            }
            let cash = i128::from(u64::from(price) * u64::from(traded));
            let buyer = &mut self.owners[buyer as usize];
            buyer.bought += u64::from(traded);
            buyer.cash -= cash;
            let seller = &mut self.owners[seller as usize];
            seller.sold += u64::from(traded);
            seller.cash += cash;
        }
        left
    }

    fn cancel(&mut self, at: u32) {
        let order = &self.orders[at as usize];
        self.answer.word("cancelled").number(order.id).number(order.quantity).end_line();
        self.remove(at);
    }

    /// Takes a resting order out of the market for good.
    fn remove(&mut self, at: u32) {
        self.dequeue(at);
        self.owners[self.orders[at as usize].owner as usize].resting -= 1;
    }

    /// Puts an order that doesn't rest behind all others at its price.
    fn enqueue(&mut self, at: u32, side: Side, price: u32, quantity: u32) {
        let level_at = self.find_or_add_level(side, price);
        let level = &mut self.levels[level_at as usize];
        level.quantity += u64::from(quantity);
        level.orders += 1;
        let ahead = mem::replace(&mut level.last, at);
        if ahead == NONE {
            level.first = at;
        } else {
            self.orders[ahead as usize].behind = at;
        }
        let order = &mut self.orders[at as usize];
        order.quantity = quantity;
        order.level = level_at;
        order.ahead = ahead;
        order.behind = NONE;
    }

    /// Takes a resting order out of its level.
    fn dequeue(&mut self, at: u32) {
        let order = &mut self.orders[at as usize];
        let quantity = mem::replace(&mut order.quantity, 0);
        let (ahead, behind) = (order.ahead, order.behind);
        let level = &mut self.levels[order.level as usize];
        level.quantity -= u64::from(quantity);
        level.orders -= 1;
        if ahead == NONE {
            level.first = behind;
        } else {
            self.orders[ahead as usize].behind = behind;
        }
        if behind == NONE {
            level.last = ahead;
        } else {
            self.orders[behind as usize].ahead = ahead;
        }
        if level.orders == 0 {
            let side = level.side;
            self.drop_empty_best_levels(side);
        }
    }

    fn drop_empty_best_levels(&mut self, side: Side) {
        let ladder = &mut self.ladders[side as usize];
        while let Some(level) = ladder.best() {
            if self.levels[level as usize].orders > 0 {
                break;
            }
            ladder.remove_best();
            self.free_levels.push(level);
        }
    }

    /// The caller puts an order there, as the level may be a new one and the best one.
    fn find_or_add_level(&mut self, side: Side, price: u32) -> u32 {
        let recent = &mut self.recent_levels[price as usize % Self::RECENT_LEVELS];
        if let Some(level) = self.levels.get(*recent as usize) {
            // Without orders it may not be in the ladder any more.
            if level.price == price && level.side == side && level.orders > 0 {
                return *recent;
            }
        }
        let new = self.free_levels.last().copied().unwrap_or(self.levels.len() as u32);
        let found = self.ladders[side as usize].find_or_insert(side.rank(price), new);
        if found.is_none() {
            let level = Level { side, price, quantity: 0, orders: 0, first: NONE, last: NONE };
            if self.free_levels.pop().is_some() {
                self.levels[new as usize] = level;
            } else {
                self.levels.push(level);
            }
        }
        *recent = found.unwrap_or(new);
        *recent
    }

    fn find_resting(&self, id: u32) -> Result<u32, Refusal> {
        self.order_by_id
            .find(id, |_| true)
            .filter(|&order| self.orders[order as usize].quantity > 0)
            .ok_or(Refusal("unknown"))
    }

    fn find_owner(&self, name: Name) -> Option<u32> {
        self.owner_by_name.find(name.hash(), |owner| self.owners[owner as usize].name == name)
    }

    fn find_or_add_owner(&mut self, name: Name) -> u32 {
        let new = self.owners.len() as u32;
        let owners = &self.owners;
        let is_same = |owner: u32| owners[owner as usize].name == name;
        if let Some(owner) = self.owner_by_name.find_or_insert(name.hash(), new, is_same) {
            return owner;
        }
        self.owners.push(Owner { name, resting: 0, newest: NONE, bought: 0, sold: 0, cash: 0 });
        new
    }
}

/// The levels of one side, sorted by rank. They lie in chunks, so that only a few have to move for
/// a new one, and the best ones are at the end, where they come and go most easily.
struct Ladder {
    /// There is always a chunk, and it may only be empty if it is the only one. An entry has the
    /// rank in its upper half and the position of the level in its lower half.
    chunks: Vec<Vec<u64>>,
    /// For each chunk, a rank that is above all in the chunks before it, but not above any in it.
    /// The one for the first chunk isn't used.
    starts: Vec<u32>,
}

impl Ladder {
    /// When a chunk has so many levels, it is split.
    const CHUNK: usize = 128;

    /// With fewer chunks than this, all of them are in the cache anyway.
    const MANY_CHUNKS: usize = 256;

    fn new() -> Self {
        Ladder { chunks: vec![Vec::new()], starts: vec![0] }
    }

    fn best(&self) -> Option<u32> {
        self.chunks[self.chunks.len() - 1].last().map(|&entry| level_of(entry))
    }

    fn best_first(&self) -> impl Iterator<Item = u32> + '_ {
        self.chunks.iter().rev().flat_map(|chunk| chunk.iter().rev()).map(|&entry| level_of(entry))
    }

    /// Gives the level that already has this rank, or else enters `new`.
    fn find_or_insert(&mut self, rank: u32, new: u32) -> Option<u32> {
        let (at, place) = self.search(rank);
        let chunk = &mut self.chunks[at];
        if let Some(&entry) = chunk.get(place).filter(|&&entry| rank_of(entry) == rank) {
            return Some(level_of(entry));
        }
        chunk.insert(place, u64::from(rank) << 32 | u64::from(new));
        if chunk.len() == Self::CHUNK {
            let mut upper = Vec::with_capacity(Self::CHUNK);
            upper.extend(chunk.drain(Self::CHUNK / 2..));
            self.starts.insert(at + 1, rank_of(upper[0]));
            self.chunks.insert(at + 1, upper);
        }
        None
    }

    fn remove_best(&mut self) {
        let last = self.chunks.len() - 1;
        self.remove_at(last, self.chunks[last].len() - 1);
    }

    /// Takes away the level with this rank, which must be there.
    fn remove(&mut self, rank: u32) {
        let (at, place) = self.search(rank);
        self.remove_at(at, place);
    }

    fn remove_at(&mut self, at: usize, place: usize) {
        self.chunks[at].remove(place);
        if self.chunks[at].is_empty() && self.chunks.len() > 1 {
            self.chunks.remove(at);
            self.starts.remove(at);
        }
    }

    /// The chunk where a rank belongs, and its place in there.
    fn search(&self, rank: u32) -> (usize, usize) {
        let at = self.chunk_for(rank);
        (at, self.chunks[at].partition_point(|&entry| rank_of(entry) < rank))
    }

    fn chunk_for(&self, rank: u32) -> usize {
        self.starts[1..].partition_point(|&start| start <= rank)
    }

    /// Reads the chunk where a rank belongs, if it is worth it. See `Market::look_ahead`.
    fn look_ahead(&self, rank: u32) -> u32 {
        const ENTRIES_IN_LINE: usize = 16;
        if self.chunks.len() < Self::MANY_CHUNKS {
            return 0;
        }
        let chunk = &self.chunks[self.chunk_for(rank)];
        chunk.iter().step_by(ENTRIES_IN_LINE).fold(0, |sum, &entry| sum ^ level_of(entry))
    }
}

fn rank_of(entry: u64) -> u32 {
    (entry >> 32) as u32
}

fn level_of(entry: u64) -> u32 {
    entry as u32
}

/// A hash table from keys to positions in a vector, with open addressing. If the keys are only
/// hashes themselves, several positions can have the same, and the caller tells which one it means.
struct Index {
    /// The key in the upper half and the position plus one in the lower half; 0 if it is free.
    /// Their number is a power of two, and at most half of them are taken.
    slots: Vec<u64>,
    taken: usize,
}

impl Index {
    /// Keys that differ only in the last bits lie side by side, since ids often count up.
    const NEIGHBOURS: usize = 8;

    fn with_capacity(entries: usize) -> Self {
        let slots = (2 * entries).next_power_of_two().max(64);
        Index { slots: vec![0; slots], taken: 0 }
    }

    fn find(&self, key: u32, is_same: impl Fn(u32) -> bool) -> Option<u32> {
        self.probe(key, is_same).ok()
    }

    /// Gives the position that is already there, or else enters `new`.
    fn find_or_insert(&mut self, key: u32, new: u32, is_same: impl Fn(u32) -> bool) -> Option<u32> {
        match self.probe(key, is_same) {
            Ok(position) => Some(position),
            Err(free) => {
                self.slots[free] = u64::from(key) << 32 | u64::from(new + 1);
                self.taken += 1;
                if 2 * self.taken > self.slots.len() {
                    self.grow();
                }
                None
            }
        }
    }

    /// The position that a key has in most cases, if it is there. Never searches.
    fn guess(&self, key: u32) -> usize {
        (self.slots[self.home(key)] as usize & 0xffff_ffff).wrapping_sub(1)
    }

    /// The position that belongs to the key, or else the slot where it can be entered.
    fn probe(&self, key: u32, is_same: impl Fn(u32) -> bool) -> Result<u32, usize> {
        let mut at = self.home(key);
        loop {
            let slot = self.slots[at];
            if slot == 0 {
                return Err(at);
            }
            let position = slot as u32 - 1;
            if (slot >> 32) as u32 == key && is_same(position) {
                return Ok(position);
            }
            at = (at + 1) & (self.slots.len() - 1);
        }
    }

    /// The slot where the search for a key starts.
    fn home(&self, key: u32) -> usize {
        let key = key as usize;
        let group = scramble((key / Self::NEIGHBOURS) as u64, 0) as usize;
        (group * Self::NEIGHBOURS + key % Self::NEIGHBOURS) & (self.slots.len() - 1)
    }

    #[cold]
    fn grow(&mut self) {
        let slots = vec![0; 2 * self.slots.len()];
        for slot in mem::replace(&mut self.slots, slots) {
            if slot != 0 {
                if let Err(free) = self.probe((slot >> 32) as u32, |_| false) {
                    self.slots[free] = slot;
                }
            }
        }
    }
}

fn scramble(a: u64, b: u64) -> u32 {
    let product = u128::from(a ^ 0x9e37_79b9_7f4a_7c15) * u128::from(b ^ 0xd1b5_4a32_d192_ed03);
    (product >> 64) as u32 ^ product as u32
}

/// 1 to 16 bytes, filled up with 0.
#[derive(Clone, Copy, PartialEq)]
struct Name([u64; 2]);

impl Name {
    fn hash(self) -> u32 {
        scramble(self.0[0], self.0[1])
    }
}

/// The first five words of a line, and how many it has.
struct Line {
    words: [Word; 5],
    count: usize,
}

struct Reader<'a> {
    text: &'a [u8],
    /// Where the next word can start.
    at: usize,
    /// How far the text was searched for spaces and line ends, always 64 bytes at once.
    searched: usize,
    /// A bit for each one found in the last 64 bytes and not passed yet, the first byte lowest.
    breaks: u64,
}

impl<'a> Reader<'a> {
    fn new(text: &'a [u8]) -> Self {
        Reader { text, at: 0, searched: 0, breaks: 0 }
    }

    /// The next line that isn't blank.
    fn next_line(&mut self) -> Option<Line> {
        let mut line = Line { words: [Word { bytes: [0, 0], len: 0 }; 5], count: 0 };
        while self.at < self.text.len() {
            let start = self.at;
            let end = self.next_break();
            self.at = end + 1;
            if end > start {
                if let Some(word) = line.words.get_mut(line.count) {
                    *word = self.word(start, end - start);
                }
                line.count += 1;
            }
            if line.count > 0 && self.text.get(end) != Some(&b' ') {
                return Some(line);
            }
        }
        Some(line).filter(|line| line.count > 0)
    }

    /// Where the next space or line end is, or else the end of the text.
    fn next_break(&mut self) -> usize {
        while self.breaks == 0 {
            if self.searched >= self.text.len() {
                return self.text.len();
            }
            self.breaks = find_breaks(&self.bytes(self.searched));
            self.searched += 64;
        }
        let place = self.searched - 64 + self.breaks.trailing_zeros() as usize;
        self.breaks &= self.breaks - 1;
        place
    }

    fn word(&self, start: usize, len: usize) -> Word {
        let first = u64::from_le_bytes(self.bytes(start)) & low_bytes(len);
        let second = if len > 8 {
            u64::from_le_bytes(self.bytes(start + 8)) & low_bytes(len - 8)
        } else {
            0
        };
        Word { bytes: [first, second], len }
    }

    /// The bytes from `start` on, with line ends behind the end of the text.
    fn bytes<const N: usize>(&self, start: usize) -> [u8; N] {
        let rest = &self.text[start..];
        rest.first_chunk()
            .copied()
            .unwrap_or_else(|| array::from_fn(|i| rest.get(i).copied().unwrap_or(b'\n')))
    }
}

/// A bit for each space and line end, the first byte lowest.
fn find_breaks(bytes: &[u8; 64]) -> u64 {
    let mut breaks = 0;
    for (i, part) in bytes.chunks_exact(8).enumerate() {
        let part = u64::from_le_bytes(array::from_fn(|i| part[i]));
        let flags = within(part, b' ', b' ') | within(part, b'\n', b'\n');
        // The product has the flags of all eight bytes side by side in its highest byte.
        breaks |= ((flags >> 7).wrapping_mul(0x0102_0408_1020_4080) >> 56) << (8 * i);
    }
    breaks
}

/// Words are checked and converted eight bytes at a time, with the first byte lowest in an
/// integer. The processor would often guess wrong where a word ends if it went byte by byte.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Word {
    /// Its first 16 bytes, filled up with 0.
    bytes: [u64; 2],
    len: usize,
}

const BUY: Word = Word::short("buy");
const SELL: Word = Word::short("sell");
const NOW: Word = Word::short("now");
const CANCEL: Word = Word::short("cancel");
const CHANGE: Word = Word::short("change");
const LEAVE: Word = Word::short("leave");
const BEST: Word = Word::short("best");
const DEPTH: Word = Word::short("depth");
const OWNER: Word = Word::short("owner");

impl Word {
    /// For at most eight bytes.
    const fn short(text: &str) -> Word {
        let mut bytes = [0; 8];
        bytes.split_at_mut(text.len()).0.copy_from_slice(text.as_bytes());
        Word { bytes: [u64::from_le_bytes(bytes), 0], len: text.len() }
    }

    fn side(&self) -> Result<Side, Refusal> {
        match *self {
            BUY => Ok(Side::Buy),
            SELL => Ok(Side::Sell),
            _ => Err(Refusal("side")),
        }
    }

    fn name(&self) -> Result<Name, Refusal> {
        let [first, second] = self.bytes;
        let is_valid = match self.len {
            0..=8 => fits_name(first, self.len),
            9..=16 => fits_name(first, 8) && fits_name(second, self.len - 8),
            _ => false,
        };
        if is_valid {
            Ok(Name(self.bytes))
        } else {
            Err(Refusal("name"))
        }
    }

    fn number(&self) -> Result<u32, Refusal> {
        let [first, second] = self.bytes;
        let number = match self.len {
            0..=8 => from_digits(first, self.len),
            9 => from_digits(first, 8).zip(from_digits(second, 1)).map(|(a, b)| a * 10 + b),
            10 => from_digits(first, 8).zip(from_digits(second, 2)).map(|(a, b)| a * 100 + b),
            _ => None,
        };
        number.and_then(|number| u32::try_from(number).ok()).ok_or(Refusal("number"))
    }

    fn quantity(&self) -> Result<u32, Refusal> {
        match self.number()? {
            0 => Err(Refusal("zero")),
            quantity => Ok(quantity),
        }
    }
}

const fn eight(byte: u8) -> u64 {
    u64::from_le_bytes([byte; 8])
}

/// A mask for the first `len` of eight bytes, or for all if it is more.
fn low_bytes(len: usize) -> u64 {
    if len < 8 {
        (1 << (8 * len)) - 1
    } else {
        u64::MAX
    }
}

/// 0x80 for each byte that is an ASCII character from `first` to `last`, 0 for all others.
fn within(bytes: u64, first: u8, last: u8) -> u64 {
    let low = bytes & eight(0x7f);
    let from_first = low + eight(0x80 - first);
    let after_last = low + eight(0x7f - last);
    from_first & !after_last & !bytes & eight(0x80)
}

/// Whether the first `len` of eight bytes are allowed in a name. The others must be 0.
fn fits_name(bytes: u64, len: usize) -> bool {
    let letters = within(bytes | eight(0x20), b'a', b'z');
    let others = within(bytes, b'0', b'9') | within(bytes, b'_', b'_');
    letters | others == low_bytes(len) & eight(0x80)
}

/// The number that the first `len` of eight bytes make, at least one. The others must be 0.
fn from_digits(bytes: u64, len: usize) -> Option<u64> {
    if within(bytes, b'0', b'9') != low_bytes(len) & eight(0x80) {
        return None;
    }
    // With zeros in front there are always eight digits. Neighbours are put together to four
    // numbers, these to two and these to one.
    let digits = (bytes & eight(0x0f)) << (64 - 8 * len);
    let pairs = (digits * 10 + (digits >> 8)) & 0x00ff_00ff_00ff_00ff;
    let fours = (pairs * 100 + (pairs >> 16)) & 0x0000_ffff_0000_ffff;
    Some((fours * 10_000 + (fours >> 32)) & 0xffff_ffff)
}

/// The eight digits of a number below `EIGHT_DIGITS`, the other way round.
fn to_digits(number: u64) -> u64 {
    let fours = (number / 10_000) | ((number % 10_000) << 32);
    // These divide both halves by 100, and then all four quarters by 10.
    let hundreds = ((fours * 5243) >> 19) & 0x0000_007f_0000_007f;
    let pairs = hundreds | ((fours - hundreds * 100) << 16);
    let tens = ((pairs * 103) >> 10) & 0x000f_000f_000f_000f;
    tens | ((pairs - tens * 10) << 8)
}

const EIGHT_DIGITS: u64 = 100_000_000;

/// Writes lines of words. A space follows each word, and `end_line` turns the last one into the end
/// of the line.
struct Answer<'a> {
    out: &'a mut [u8],
    buffer: Vec<u8>,
    /// How much of the buffer is in use. At the start of a line there is room for the longest one.
    filled: usize,
    /// How much was in the buffer before, whether `out` had room for it or not.
    flushed: u64,
}

impl<'a> Answer<'a> {
    const BUFFER: usize = 1 << 15;
    const LONGEST_LINE: usize = 128;

    fn new(out: &'a mut [u8]) -> Self {
        Answer { out, buffer: vec![0; Self::BUFFER], filled: 0, flushed: 0 }
    }

    fn word(&mut self, word: &str) -> &mut Self {
        self.put(word.as_bytes(), word.len());
        self.put(b" ", 1);
        self
    }

    fn name(&mut self, name: Name) -> &mut Self {
        for part in name.0 {
            self.put(&part.to_le_bytes(), 8 - part.leading_zeros() as usize / 8);
        }
        self.put(b" ", 1);
        self
    }

    fn number(&mut self, number: impl Into<u64>) -> &mut Self {
        self.digits(number.into());
        self.put(b" ", 1);
        self
    }

    fn signed(&mut self, number: i128) -> &mut Self {
        if number < 0 {
            self.put(b"-", 1);
        }
        self.many_digits(number.unsigned_abs());
        self.put(b" ", 1);
        self
    }

    fn end_line(&mut self) {
        self.buffer[self.filled - 1] = b'\n';
        if self.filled > Self::BUFFER - Self::LONGEST_LINE {
            self.flush();
        }
    }

    fn digits(&mut self, number: u64) {
        if number >= EIGHT_DIGITS {
            self.digits(number / EIGHT_DIGITS);
            self.last_digits(number % EIGHT_DIGITS);
            return;
        }
        let digits = to_digits(number);
        let zeros = (digits.trailing_zeros() as usize / 8).min(7);
        self.put(&((digits | eight(b'0')) >> (8 * zeros)).to_le_bytes(), 8 - zeros);
    }

    fn many_digits(&mut self, number: u128) {
        if let Ok(number) = u64::try_from(number) {
            self.digits(number);
        } else {
            self.many_digits(number / u128::from(EIGHT_DIGITS));
            self.last_digits((number % u128::from(EIGHT_DIGITS)) as u64);
        }
    }

    /// Eight digits, also if there are zeros in front.
    fn last_digits(&mut self, number: u64) {
        self.put(&(to_digits(number) | eight(b'0')).to_le_bytes(), 8);
    }

    /// Writes all of `bytes`, but the next ones come after the first `len`. To copy a fixed number
    /// is quicker.
    fn put(&mut self, bytes: &[u8], len: usize) {
        self.buffer[self.filled..][..bytes.len()].copy_from_slice(bytes);
        self.filled += len;
    }

    #[cold]
    fn flush(&mut self) {
        let start = self.flushed as usize;
        if let Some(room) = self.out.get_mut(start..).and_then(|rest| rest.get_mut(..self.filled)) {
            room.copy_from_slice(&self.buffer[..self.filled]);
        }
        self.flushed += self.filled as u64;
        self.filled = 0;
    }

    /// The length of the whole answer, or the highest number there is if it is longer than that.
    fn finish(mut self) -> u32 {
        self.flush();
        u32::try_from(self.flushed).unwrap_or(u32::MAX)
    }
}

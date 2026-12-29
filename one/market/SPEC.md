# A matching engine

One function reads a text with commands, one on each line, and writes a text with answers.

    uint32_t run(const uint8_t *text, uint32_t text_len, uint8_t *out, uint32_t out_len);

It gives the number of bytes of the whole answer. If that is more than `out_len`, what is in `out` doesn't matter. Each call starts with an empty market, and nothing stays behind after it: no memory is lost.
Any bytes at all may come in. It never crashes and never reads or writes outside of the two buffers. `text_len` is less than 2^31.

## Lines

- Lines end with `\n`. The last one may lack it. An empty line, or one of spaces only, gives no answer.
- Words are separated by one or more spaces. Spaces at the start and the end don't matter. Any other byte belongs to a word, also a tab or `\r`.
- A **number** is 1 to 10 digits `0` to `9`, from 0 to 4294967295. Zeros in front are fine as long as there are at most 10 digits.
- A **name** is 1 to 16 bytes, each a letter `a`-`z`, `A`-`Z`, a digit or `_`.
- Each answer line ends with `\n`.

## Orders

An order has an id, an owner, a side, a price and a quantity. It rests in the market until all of it is traded or it is cancelled. Buyers with a higher price come first, sellers with a lower price come first, and at the same price who came
first comes first.

## Commands

**`buy ID OWNER PRICE QTY`** and **`sell ID OWNER PRICE QTY`**: a new order. Answer `ok ID`. Then it trades with resting orders of the other side, best first, as long as the prices allow it: a buyer pays at most their price, a seller gets at least
theirs. Each trade is one line `trade ID RESTING PRICE QTY`, with the id of the new order, the id of the resting one, the price of the *resting* order, and how much changed hands. What is left rests at its price, behind all others there.

- An owner never trades with themselves. If the next resting order to trade with belongs to the same owner, that resting order is cancelled, with a line `cancelled RESTING QTY` and the quantity it still had. Then it goes on with the next.

**`now ID OWNER SIDE QTY`**, where SIDE is `buy` or `sell`: a new order that trades at any price, best first, by the same rules. What is left doesn't rest: one last line `unfilled ID QTY` if that is more than 0. The first answer is `ok ID`.

**`cancel ID`**: takes a resting order away. Answer `cancelled ID QTY` with the quantity it still had.

**`change ID PRICE QTY`**: gives a resting order another price and quantity. Answer `changed ID`. If the price is the same and the quantity isn't more than it still has, it keeps its place. In any other case it goes behind all others at
the new price, and before that it trades like a new order would, with the same lines.

**`leave OWNER`**: cancels all resting orders of an owner, in the order in which their ids first came, each with a line `cancelled ID QTY`. After these lines comes `left OWNER COUNT`. A `change` doesn't alter when an id came.

**`best`**: `best BUYPRICE BUYQTY SELLPRICE SELLQTY`: the best price on each side and the sum of the quantities at that price, `- -` in place of both for a side without orders.

**`depth N`**: up to N price levels of each side, best first. First the buyers, `B PRICE QTY COUNT`, then the sellers, `S PRICE QTY COUNT`, with the sum of the quantities and the number of orders. After these lines `end`.

**`owner NAME`**: `owner NAME ORDERS BOUGHT SOLD CASH`. ORDERS is how many orders rest, BOUGHT and SOLD how much was traded in all, CASH the sum of price times quantity of all sales less that of all purchases. CASH may be negative. A name that was never used
in an accepted order gets zeros. Sums of quantities fit an unsigned word of 64 bits, and CASH a signed one of 128 bits.

## What is refused

One line, and nothing changes. The first of these that applies:

1. `error command`: the first word is no command.
2. `error words`: another number of words than the command has.
3. `error number`: a word that should be a number isn't one. `error name`: the same for a name. `error side`: SIDE is neither `buy` nor `sell`. Words are looked at from left to right, and the first wrong one counts.
4. `error zero`: QTY is 0. A price may be 0.
5. For `buy`, `sell` and `now`: `error used`, if there was ever an accepted order with this id. For `cancel` and `change`: `error unknown`, if no order with this id rests now.

ID is a number. N in `depth` is a number and may be 0.

## How it is judged

- The answers must be right, byte for byte.
- It should be fast for a million commands with many orders resting, prices spread over a few thousand levels, tens of thousands of owners, and also if all orders have the same price or each another one. No command may take time that grows with all orders that rest,
  other than `leave` and `depth`, which may take time for each order or level that they name.
- The program should be good to read. Comments only where something isn't obvious.

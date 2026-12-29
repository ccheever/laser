// Calls that TypeScript shall take, and some that it shall not. `r/tests/js.py` runs `tsc --strict` over this if there is one. A line under
// `@ts-expect-error` that is fine is an error itself.
import * as S from './kinds.mjs'
import type { Person, Row, RowColumns, Value, Fault, FaultError } from './kinds.mjs'

const same = <T,>(x: T) => x                                // and what comes out has to be exactly this
const row: Row = { id: 1, price: 2.5, qty: 3, active: true }
const rows: readonly Row[] = [row], cols: RowColumns = S.Row.columns(10), mine: RowColumns = { id: new Uint32Array(1), price: new Float64Array(1), qty: new Float32Array(1), active: new Uint8Array(1) }
same<Row>(S.echo_Row(row)), same<Row[]>(S.by_field(rows)), same<Row[]>(S.by_field(cols)), same<Row[]>(S.by_field(mine))
cols.price[3] = 1.5, S.half_rows(cols, 10), S.half_rows(mine, 1)
same<number>(S.echo_f32(0.1)), same<bigint>(S.echo_u64(5n)), same<string>(S.echo_text('x')), same<boolean>(S.echo_bool(true)), same<Fault>(S.echo_Fault('Late'))
same<Float32Array>(S.echo_list_f32([1, 2])), S.echo_list_f32(new Float32Array(3)), same<Uint8Array>(S.echo_list_u8('text')), same<boolean[]>(S.echo_list_bool([true]))
S.turn_f32(new Float32Array(3)), S.turn_f32(S.memory.array(Float32Array, 3)), S.echo_f32_16(new Float32Array(16)), S.echo_Row_2([row, row])
const person = { name: 'Ann', scores: [1, 2], rows: [row], tags: ['a'], value: { is: 'At', p: { x: 1, y: 2 }, xs: [1] }, flags: [true] } as const
const back: Person = S.echo_Person(person)
S.echo_Person(back), S.echo_list_Person([person, back])
const told = (v: Value): string => v.is === 'Nothing' ? '' : v.is === 'Int' ? `${v.n + 1n}` : v.is === 'Text' ? v.t : v.is === 'At' ? `${v.p.x + v.xs[0]!}` : `${v.a && v.b}`
told(S.echo_Value({ is: 'Int', n: 5n })), told({ is: 'Nothing' })
try { S.or_word(1, 'Full', true) } catch (e) { const why: Fault = (e as FaultError).why; same(why) }
{
  using bag = S.bag([1, 2, 3])
  bag.put(4, 'x'), same<Uint32Array>(bag.all()), same<number>(bag.at(0)), same<string>(bag.take()), bag.pour(new S.Bag()), same<bigint>(S.sum_of(1, bag))
  bag.bag_each({ each: (x, i) => x + i })
}
same<Float64Array>(S.map([1, 2], { done() {}, each: (x) => x * 2 })), S.picked(1n, { pick: (x) => x > 0n ? 'Full' : 'Late' })

// @ts-expect-error a number is no bigint
S.echo_u64(5)
// @ts-expect-error nor the other way round
S.echo_u32(5n)
// @ts-expect-error a string is no number
S.echo_f64('1')
// @ts-expect-error no such case
S.echo_Fault('Mising')
// @ts-expect-error a field is missing
S.echo_Row({ id: 1, price: 2, qty: 3 })
// @ts-expect-error a field is of another type
S.by_field([{ ...row, active: 1 }])
// @ts-expect-error another kind of array
S.echo_list_f32(new Float64Array(3))
// @ts-expect-error a plain array cannot change in place
S.turn_f32([1, 2, 3])
// @ts-expect-error nor can objects
S.half_rows([row], 1)
// @ts-expect-error a column of another kind
S.half_rows({ ...mine, qty: new Float64Array(1) }, 1)
// @ts-expect-error not two of them
S.echo_Row_2([row])
// @ts-expect-error a part of a case is missing
S.echo_Value({ is: 'Int' })
// @ts-expect-error something else than a Bag
S.sum_of(1, {})
// @ts-expect-error an argument too few
S.add_to(new Float64Array(3))
// @ts-expect-error the function that it calls is missing
S.map([1, 2])
// @ts-expect-error and here it gives something else
S.map([1, 2], { done() {}, each: () => 'x' })
// @ts-expect-error nothing comes back
S.turn_f32(new Float32Array(1)).length

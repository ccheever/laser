-- @ref LLP 0049.017.014#grouped-updates
import Chain

-- One executable description per fixed set of images. A proof author
-- may use other functions to establish the rules, but must show that
-- their program agrees with these cuts before applying replay here.
namespace Mapped
open Route Lap Rows Envelope

structure Images where
  caller : Image
  validator : Image
  updater : Image
  peer : Image

def loop (a : Image) (i n : Nat) (exits : List Nat) : Step :=
  fun r m => execute (a.code i n)
    {observe (exits.map a.pc) with canStop := fun l => !l.events.isEmpty}
    (n+1) (a.pc i) {r := r} ⟨m,[]⟩

def site (a : Image) : Producer.Site where
  fast := ⟨⟨a.pc 76,a.pc 81,a.pc 2,a.pc 70,a.pc 169,a.pc 30,
            a.block 62 8 [76],a.block 76 5 [2,81],a.block 163 6 [70,169],
            a.block 70 6 [76,30],(a.words.drop 81).take 82⟩,
           ⟨a.pc 35,a.pc 46,a.pc 181,a.block 30 5 [46,35],loop a 35 11 [35,46,181]⟩,
           ⟨a.pc 170,a.pc 177,a.pc 176,a.block 169 1 [170],loop a 170 6 [170,176,177]⟩⟩
  tiny := ⟨a.pc 11,a.pc 17,a.pc 54,a.block 8 3 [11,17],loop a 11 6 [11,17,54]⟩
  splitPC := a.pc 2
  smallPC := a.pc 8
  checkPC := a.pc 20
  zeroPC := a.pc 50
  onePC := a.pc 57
  suffixPC := a.pc 30
  groupsPC := a.pc 62
  enter := fun r m => execute (a.code 0 2 ++ a.code 6 2) (observe [a.pc 2,a.pc 8,a.pc 20])
    5 a.base {r := r} ⟨m,[]⟩
  probe := a.block 20 10 [50,57,30,62]

def writer (a : Image) (i n : Nat) : Denial.Writer :=
  fun r m => execute (a.code i n) Slot.writePolicy n (a.pc i) {r := r} (m,[])

def reject (a : Image) : Producer.Reason → Denial.Writer
  | .short => writer a 54 3
  | .zero => writer a 50 4
  | .one => writer a 57 5
  | .suffix => writer a 181 3
  | .replay => writer a 177 4

def port (p : Images) : Slot.Interface where
  short := writer p.validator 17 3
  full := writer p.validator 46 4
  inspect := fun r m =>
    let a := p.caller
    execute (a.code 14 1 ++ a.code 20 12)
      (Slot.nextCall p.updater.base (a.pc 32) (a.pc 15) (a.pc 34) m)
      12 (a.pc 14) {r := r} (none,[])
  abort := p.caller.pc 15
  report := p.caller.pc 34
  retPC := p.caller.pc 32

def program (p : Images) : Chain.Program where
  caller := p.caller
  update := p.updater
  site := site p.validator
  port := port p
  failure := reject p.validator
  width := writer p.validator 2 4
  setup := fun r m => execute (p.updater.code 87 4)
    {tailPolicy (p.updater.pc 91) with canStop := fun _ => true}
    5 (p.updater.pc 87) {r := r} ⟨m,[]⟩
  tail := fun r m => execute (p.updater.code 91 9) (tailPolicy (p.updater.pc 91))
    10 (p.updater.pc 91) {r := r} ⟨m,[]⟩
  other := fun r m => execute (p.peer.code 0 11) (tracing (p.peer.pc 1) false)
    12 (p.peer.pc 1) {r := r} ⟨m,[]⟩

def Zeroed (p : Images) :=
  ∀ r m, execute (p.peer.code 0 11) (tracing (p.peer.pc 1) true) 2 p.peer.base {r := r} ⟨m,[]⟩ =
    some (.next (change r 10 0) ⟨m,[]⟩)

structure Bound (p : Images) : Prop where
  sizes : p.caller.words.length = 41 ∧ p.validator.words.length = 184 ∧
    p.updater.words.length = 242 ∧ p.peer.words.length = 11
  target : (program p).site.splitPC - 8 = p.validator.base
  other : Zeroed p
  run : Chain.Checked (program p)

theorem replay {p : Images} (bound : Bound p) (r : Regs) (m mem : Memory)
    (v : Nat → Lanes.Values) (frame : Wrapper.Room r) (room : Chain.Room r) :
    Chain.Outcome (program p) r m mem v :=
  Chain.replay bound.run r m mem v frame room

end Mapped

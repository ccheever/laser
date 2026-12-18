-- @ref LLP 0049.017.010.001#byte-inputs-and-register-schedules
import ByteAccess
import WalkSource

open ArmBlock ArmBlock.ByteAccess Laser.Edit Laser.Edit.K.Product Laser.Portable
namespace PCs.Machine
set_option maxRecDepth 4096
set_option maxHeartbeats 1200000

inductive Exit where
  | cursor | joined | capacity

structure Plan where
  early : Bool
  saved : Bool
  wide : Bool
  exit : Exit

def Plan.bad (a : Plan) := match a.exit with | .capacity => 24 | _ => 19
def Plan.done (a : Plan) := match a.exit with | .capacity => 19 | _ => 20

def minus : ArmBlock.Op := .act (.sub false 14 1 (.lsl 9 0))
def save : ArmBlock.Op := .act (.copy 10 9)
def data (a : Plan) : ArmBlock.Op := .loadByte 13 0 (if a.saved then 10 else 9)
def sizeByte : ArmBlock.Op := .loadByte 13 4 13

def program (a : Plan) : List ArmBlock.Op :=
  [.act (.cmp 5 (.imm 256)), .branch .ne a.bad, .act (.cmp 3 (.lsl 1 0)),
   .act (.select false 11 3 1 .lo), .zero 11 a.bad, .act (.mov 9 0),
   if a.early then minus else save, if a.early then save else data a,
   if a.early then data a else sizeByte, if a.early then sizeByte else minus,
   .act (.cmp 13 (.imm 0)), .act (.ccmp 14 13 .ne 0), .branch .lo a.bad,
   .storePost 9 2 (.plus 4), .act (.add a.wide 9 9 (.lsl 13 0)),
   (match a.exit with
     | .joined => .act (.subs32 11 11 1)
     | _ => .act (.sub false 11 11 (.imm 1)))] ++
  match a.exit with
  | .cursor =>
    [.act (.cmp 9 (.lsl 1 0)), .branch .hs 20, .nonzero 11 6,
     .act (.mov 10 limit), .output64 10 6 (.plus 0), .act (.mov 0 0), .ret]
  | .joined =>
    [.act (.ccmp 9 1 .ne 2), .branch .lo 6, .jump 23,
     .act (.mov 10 limit), .output64 10 6 (.plus 0), .act (.mov 0 0), .ret,
     .act (.cmp 9 (.lsl 1 0)), .branch .hs 20, .jump 19]
  | .capacity =>
    [.zero 11 22, .act (.cmp 9 (.lsl 1 0)), .branch .lo 6,
     .output64 10 6 (.plus 0), .act (.mov 0 0), .ret,
     .act (.cmp 9 (.lsl 1 0)), .branch .hs 19, .act (.mov 10 limit), .jump 19]

def frame : ArmBlock.Frame := ⟨[0,2,9,10,11,13,14].contains,fun _ => false,true⟩
def matchesPlan (ws : Words) (a : Plan) :=
  ws.length = (program a).length ∧ Path.decodeAll ws = (program a).map some ∧ frame.check ws = true

variable {ws : Words} {a : Plan} {e : Env} {s : State} {c d t : View} {h : Heap}
  {es : List Event} {r : Row} {p n : Nat} {b : Bytes}

theorem instruction (ok : matchesPlan ws a) (pc : Nat) :
    fetch ws pc = (program a)[pc]? := by
  rw [← Path.lookup,ok.2.1,List.getElem?_map]
  cases (program a)[pc]? <;> rfl

def permits (c t : View) : Permission := fun base p =>
  (base = 0 ∧ c.base ≤ p ∧ p < c.base+c.len) ∨
  (base = 4 ∧ t.base ≤ p ∧ p < t.base+t.len)

def models (e : Env) (h : Heap) :=
  ∀ i, e.read (4*i) = some (h i).toNat

def event (pair : Nat × Nat) : Event := .wrote (pair.1/4) (Laser.Edit.word pair.2)
def Result (ws : Words) (c d t : View) (e : Env) (k : Nat) (s : State)
    (es : List Event) (r : Row) :=
  ∃ w u, Run ws (permits c t) e k s w (r.see d) u ∧
    r.events = w.reverse.map event ++ es ∧ models (ArmBlock.Edit.replay e w) r.heap ∧
    ArmBlock.Edit.SlotFor 8 e w

theorem step {op k j z} (code : fetch ws k = some op)
    (go : next e k s op = some (j,z)) (rest : Result ws c d t e j z es r) :
    Result ws c d t e k s es r := by
  obtain ⟨w,u,run,pf⟩ := rest
  exact ⟨w,u,.step code go run,pf⟩

theorem read {k reg base i q val} (code : fetch ws k = some (.loadByte reg base i))
    (empty : s.result = none) (addr : s.r base + s.r i = q) (fit : q < 2^64)
    (live : permits c t base q) (cell : atByte e q = some val)
    (rest : Result ws c d t e (k+1) (s.set reg val) es r) :
    Result ws c d t e k s es r := by
  obtain ⟨w,u,run,pf⟩ := rest
  exact ⟨w,u,.read code empty addr fit live cell run,pf⟩

structure Ranges (c d t : View) (e : Env) : Prop where
  code : legal c d
  sizes : legal t d
  slot : e.output % 8 = 0
  endSlot : e.output + 8 ≤ 2^64
  outside : separate ⟨e.output,8⟩ d
  text : separate c ⟨e.output/4,2⟩
  constants : separate t ⟨e.output/4,2⟩

structure MemoryAt (c d t : View) (e : Env) (h : Heap) (b : Bytes) : Prop
    extends Ranges c d t e where
  mem : models e h
  src : ∀ i, i < c.len → atByte e (c.base+i) = some (b (c.base+i)).val
  tab : ∀ i, i < t.len → atByte e (t.base+i) = some (b (t.base+i)).val

theorem startMemory (safe : Ranges c d t e) (m : models e h) :
    MemoryAt c d t e h (projected h) := by
  unfold models at m
  refine ⟨safe,m,?_,?_⟩ <;> intros <;> simp [atByte,m,projected]

theorem saveCell (mem : MemoryAt c d t e h b) (free : n < d.len) (small : p < limit) :
    MemoryAt c d t (ArmBlock.Edit.replay e [(4*(d.base+n),p)])
      (write h (d.base+n) (Laser.Edit.word p)) b := by
  have unchanged (v : View) (apart : separate v d) (i : Nat) (live : i < v.len) :
      atByte (ArmBlock.Edit.replay e [(4*(d.base+n),p)]) (v.base+i) = atByte e (v.base+i) := by
    have diff : 4*((v.base+i)/4) ≠ 4*(d.base+n) := by unfold separate at apart; omega
    simp [atByte, ArmBlock.Edit.replay, applyWrites, update, diff]
  refine ⟨⟨mem.code, mem.sizes, mem.slot, mem.endSlot, mem.outside, mem.text, mem.constants⟩,?_,fun i hi => (unchanged c mem.code.2.2.2.2 i hi).trans (mem.src i hi),
    fun i hi => (unchanged t mem.sizes.2.2.2.2 i hi).trans (mem.tab i hi)⟩
  intro i
  by_cases hit : i = d.base+n
  · simp [ArmBlock.Edit.replay, applyWrites, update, write, hit, BitVec.toNat_ofNat,
      Nat.mod_eq_of_lt (show p < 2^32 from small)]
  · simp [ArmBlock.Edit.replay, applyWrites, update, write, hit, mem.mem i,
      show 4*i ≠ 4*(d.base+n) by omega]
end PCs.Machine

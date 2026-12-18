-- @ref LLP 0049.017.010.001#byte-inputs-and-register-schedules
-- @ref LLP 0050.001.008#moving-the-pc-field
import Field

open ArmBlock ArmBlock.ByteAccess Laser.Edit Laser.Edit.K.Product Laser.Portable
namespace PCs.Machine
set_option maxRecDepth 4096
set_option maxHeartbeats 1200000

structure Plan where
  early : Bool
  saved : Bool
  wide : Bool
  joined : Bool

def minus : ArmBlock.Op := .act (.sub false 14 1 (.lsl 9 0))
def save : ArmBlock.Op := .act (.copy 10 9)
def data (a : Plan) : ArmBlock.Op := .loadByte 13 0 (if a.saved then 10 else 9)
def sizeByte : ArmBlock.Op := .loadByte 13 4 13

def program (f : Field) (a : Plan) : List ArmBlock.Op :=
  [.act (.cmp 5 (.imm 256)), .branch .ne 19, .act (.cmp 3 (.lsl 1 0)),
   .act (.select false 11 3 1 .lo), .zero 11 19, .act (.mov 9 0),
   if a.early then minus else save, if a.early then save else data a,
   if a.early then data a else sizeByte, if a.early then sizeByte else minus,
   .act (.cmp 13 (.imm 0)), .act (.ccmp 14 13 .ne 0), .branch .lo 19,
   .storePost 9 2 (.plus (4*f.stride)), .act (.add a.wide 9 9 (.lsl 13 0)),
   if a.joined then .act (.subs32 11 11 1) else .act (.sub false 11 11 (.imm 1)),
   if a.joined then .act (.ccmp 9 1 .ne 2) else .act (.cmp 9 (.lsl 1 0)),
   if a.joined then .branch .lo 6 else .branch .hs 20,
   if a.joined then .jump 23 else .nonzero 11 6,
   .act (.mov 10 limit), .output64 10 6 (.plus 0), .act (.mov 0 0), .ret] ++
  (if a.joined then [.act (.cmp 9 (.lsl 1 0)), .branch .hs 20, .jump 19] else [])

def frame : ArmBlock.Frame := ⟨[0,2,9,10,11,13,14].contains,fun _ => false,true⟩
def matchesPlan (f : Field) (ws : Words) (a : Plan) :=
  ws.length = (if a.joined then 26 else 23) ∧ Path.decodeAll ws = (program f a).map some ∧ frame.check ws = true

variable {f : Field} {ws : Words} {a : Plan} {e : Env} {s : State} {c d t : View} {h : Heap}
  {es : List Event} {r : Row} {p n : Nat} {b : Bytes}

theorem instruction (ok : matchesPlan f ws a) (pc : Nat) :
    fetch ws pc = (program f a)[pc]? := by
  rw [← Path.lookup,ok.2.1,List.getElem?_map]
  cases (program f a)[pc]? <;> rfl

def permits (c t : View) : Permission := fun base p =>
  (base = 0 ∧ c.base ≤ p ∧ p < c.base+c.len) ∨
  (base = 4 ∧ t.base ≤ p ∧ p < t.base+t.len)

def models (e : Env) (h : Heap) :=
  ∀ i, e.read (4*i) = some (h i).toNat

def event (pair : Nat × Nat) : Event := .wrote (pair.1/4) (Laser.Edit.word pair.2)
def Result (f : Field) (ws : Words) (c d t : View) (e : Env) (k : Nat) (s : State)
    (es : List Event) (r : Row) :=
  ∃ w u, Run ws (permits c t) e k s w (r.see d) u ∧
    r.events = w.reverse.map (f.event d) ++ es ∧ f.models d (ArmBlock.Edit.replay e w) r.heap ∧
    ArmBlock.Edit.SlotFor 8 e w

theorem step {op k j z} (code : fetch ws k = some op)
    (go : next e k s op = some (j,z)) (rest : Result f ws c d t e j z es r) :
    Result f ws c d t e k s es r := by
  obtain ⟨w,u,run,pf⟩ := rest
  exact ⟨w,u,.step code go run,pf⟩

theorem read {k reg base i q val} (code : fetch ws k = some (.loadByte reg base i))
    (empty : s.result = none) (addr : s.r base + s.r i = q) (fit : q < 2^64)
    (live : permits c t base q) (cell : atByte e q = some val)
    (rest : Result f ws c d t e (k+1) (s.set reg val) es r) :
    Result f ws c d t e k s es r := by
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

-- Logical permissions never grant access to padding. Require the
-- physical extent before replay, regardless of how early the scan exits.
structure Backed (f : Field) (c d t : View) (e : Env) : Prop where
  fits : d.base+(f.region d).len ≤ 2^62
  bytes : separate c (f.region d)
  widths : separate t (f.region d)
  answer : separate ⟨e.output,8⟩ (f.region d)

structure MemoryAt (f : Field) (c d t : View) (e : Env) (h : Heap) (b : Bytes) : Prop
    extends Ranges c d t e where
  storage : Backed f c d t e
  mem : f.models d e h
  src : ∀ i, i < c.len → atByte e (c.base+i) = some (b (c.base+i)).val
  tab : ∀ i, i < t.len → atByte e (t.base+i) = some (b (t.base+i)).val

theorem positioned (safe : Ranges c d t e) (space : Backed f c d t e) (m : f.models d e h) :
    MemoryAt f c d t e h (projected h) := by
  have read (v : View) (apart : separate v (f.region d)) (i : Nat) (hi : i < v.len) :
      atByte e (v.base+i) = some (projected h (v.base+i)).val := by
    have w := m ((v.base+i)/4)
    rw [f.disjoint d apart hi] at w
    simp [atByte,w,projected]
  exact ⟨safe,space,m,read _ space.bytes,read _ space.widths⟩

theorem startMemory (safe : Ranges c d t e) (m : models e h) :
    MemoryAt Field.dense c d t e h (projected h) := by
  have eq : Field.dense.region d = d := by simp [Field.region,Field.dense]
  have space : Backed Field.dense c d t e := by
    constructor <;> rw [eq]
    exact safe.code.2.2.2.1
    exact safe.code.2.2.2.2
    exact safe.sizes.2.2.2.2
    exact safe.outside
  exact positioned safe space m

theorem saveCell (mem : MemoryAt f c d t e h b) (free : n < d.len) (small : p < limit) :
    MemoryAt f c d t (ArmBlock.Edit.replay e [(f.addr d n,p)])
      (write h (d.base+n) (Laser.Edit.word p)) b := by
  have unchanged (v : View) (apart : separate v (f.region d)) (i : Nat) (live : i < v.len) :
      atByte (ArmBlock.Edit.replay e [(f.addr d n,p)]) (v.base+i) = atByte e (v.base+i) := by
    have span := f.live d free
    have len := Nat.le_mul_of_pos_left d.len f.positive
    have base : (f.region d).base = d.base := rfl
    have pos : 0 < (f.region d).len := Nat.lt_of_lt_of_le (by omega) len
    have diff : 4*((v.base+i)/4) ≠ f.addr d n := by unfold separate at apart; omega
    simp [atByte, ArmBlock.Edit.replay, applyWrites, update, diff]
  refine ⟨⟨mem.code, mem.sizes, mem.slot, mem.endSlot, mem.outside, mem.text, mem.constants⟩,
    ⟨mem.storage.fits,mem.storage.bytes,mem.storage.widths,mem.storage.answer⟩,
    f.cell d mem.mem free small,fun i hi => (unchanged c mem.storage.bytes i hi).trans (mem.src i hi),
    fun i hi => (unchanged t mem.storage.widths i hi).trans (mem.tab i hi)⟩
end PCs.Machine

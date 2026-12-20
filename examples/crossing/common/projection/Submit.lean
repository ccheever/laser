-- @ref LLP 0049.017.014#chunk-contracts
import Transfer
import Paths

namespace Submit
open Route Lap Pause Walking Rows Transfer Regions

-- Two register instruction families used by the native ABI adapter.
-- Local interpretations. No memory, control, flags, SP or ZR variants.
inductive RegOp where
  | high (dst src shift : Nat)
  | addUXTW (dst base index shift : Nat)
  deriving DecidableEq

def parse (w : Nat) : Option RegOp := do
  guard (w < 2^32)
  let d := w % 32
  let a := w / 32 % 32
  guard (d != 31 && a != 31)
  if w &&& 0xffc0fc00 == 0xd340fc00 then return .high d a (w / 65536 % 64)
  let b := w / 65536 % 32
  let k := w / 1024 % 8
  guard (b != 31 && k ≤ 4)
  if w &&& 0xffe0e000 == 0x8b204000 then return .addUXTW d a b k
  none

def applyOp (s : State) : RegOp → State
  | .high d a k => s.set d (s.r a >>> k)
  | .addUXTW d a b k => s.set d (s.r a + (low (s.r b) <<< k))

def policy : Policy Log Outcome := {Framed.full with
  fetch := fun pc w => if (parse w).isSome then some (.plugin w) else extended pc w
  step := fun w s l => (parse w).map fun op => (applyOp s op,l)}

def sp (r : Regs) := r 31-32
def beforeCall (r : Regs) : State :=
  let base := sp r
  let x := change (change r 31 base) 29 (base+16)
  let y := change (change x 9 (r 1)) 8 (r 0)
  let z := change (change y 1 (low (r 2))) 3 (base+8)
  {r:=change (change z 0 (r 1)) 2 (r 0)}

def saved (r : Regs) (l : Log) :=
  Framed.save (Framed.save l (sp r+16) (r 29)) (sp r+16+8) (r 30)

def args (a : Image) (r : Regs) :=
  ((beforeCall r).set 30 (Direct.link (a.pc 9))).r

def afterCall (t : Regs) (l : Log) :=
  let w := Slot.load64 l.mem (t 31+8)
  let u := change (change t 8 w) 9 (w >>> 32)
  let x := change u 0 ((w >>> 32) + (low w <<< (0 : Nat)))
  let z := change (Wrapper.setPair x l.mem (t 31+16) 29 30) 31 (t 31+32)
  let read := Framed.read (Framed.read (Framed.read l (t 31+8)) (t 31+16)) (t 31+16+8)
  Outcome.done z (z 30) read

def invoke (a : Image) (f : Direct.Table Log) (i : Nat) (r : Regs) (l : Log) :=
  (mark a i {r:=r} l).run (code a) (Direct.install policy f)

structure Sites (a : Image) (dest : Nat) : Prop where
  site : Direct.Site (code a) policy (a.pc 9) dest
  entry : ∀ f r l, (mark a 0 {r:=r} l).run (code a)
    (Pause.before (Direct.install policy f) [a.pc 9]) (9+1) =
      some (mark a 9 (beforeCall r) (saved r l))
  finish : ∀ f t l n, t 0 = 0 → invoke a f 10 t l (n+7) = some (afterCall t l)

variable {a : Image} {p : Mapped.Images} {r : Regs} {o : Nat} {l : Log}

-- State exactly which eight-byte fields must survive K. These are
-- host frame assumptions, independent of packet contents or results.
def slots (r : Regs) := [sp r+16,sp r+16+4,sp r+16+8,sp r+16+8+4]

structure Ready (a : Image) (r : Regs) (v : View (args a r) o) : Prop where
  layout : Layout (args a r)
  aligned : (r 31).toNat % 16 = 0 ∧ 128 ≤ (r 31).toNat
  separated : ∀ j, v.pos j ∉ slots r
  guard : ∀ x ∈ slots r, ¬(stack (args a r)).has x ∧
    ¬(output (args a r)).has x ∧ ¬(packet (args a r)).has x

theorem initial {v : View (args a r) o} (fit : Ready a r v) (l : Log) :
    store v (saved r l).mem = store v l.mem := by
  funext j
  have away := fit.separated j
  simp only [slots,List.mem_cons,List.not_mem_nil,or_false,not_or] at away
  unfold store saved Framed.save
  dsimp only
  rw [Slot.put64,Slot.put64,Lap.frame _ _ _ _ away.2.2.2,Lap.frame _ _ _ _ away.2.2.1,
    Lap.frame _ _ _ _ away.2.1,Lap.frame _ _ _ _ away.1]

theorem intact {v : View (args a r) o} {m : Memory} (fit : Ready a r v)
    (same : PublicCall.Exterior (args a r) (saved r l).mem m) :
    Slot.load64 m (sp r+16) = r 29 ∧ Slot.load64 m (sp r+16+8) = r 30 := by
  have kept (x) (h : x ∈ slots r) : m x = (saved r l).mem x := by
    obtain ⟨st,out,no⟩ := fit.guard x h
    exact same x st out no
  have fp := kept (sp r+16) (by simp [slots])
  have fp' := kept (sp r+16+4) (by simp [slots])
  have dst := kept (sp r+16+8) (by simp [slots])
  have dst' := kept (sp r+16+8+4) (by simp [slots])
  rw [Slot.load64,Slot.load64,fp,fp',dst,dst']
  constructor
  · have first := Stack.back l.mem (sp r+16) (r 29)
    simpa [Slot.load64,saved,Framed.save,Slot.put64,put,BitVec.add_assoc] using first
  · exact Stack.back _ _ _

theorem debit (w : Word) : ((w >>> (32 : Nat)) + (low w <<< (0 : Nat))).toNat = status w := by
  simp only [BitVec.shiftLeft_zero,BitVec.toNat_add,Batch.low_nat,BitVec.toNat_ushiftRight,
    Nat.shiftRight_eq_div_pow]
  unfold status O2.word
  have h := w.isLt
  exact Nat.mod_eq_of_lt (by omega)

def call (p : Mapped.Images) (body : Direct.Body Log) : Direct.Body Log := fun s l => do
  let .done t link m ← PublicCall.executeAll p body s.r l 34 | none
  return ({r:=t},link,m)

def bindCall (p : Mapped.Images) (body : Direct.Body Log) : Direct.Table Log :=
  fun pc => if pc = ↑p.caller.base then some (call p body) else none

def lookup (p : Mapped.Images) (fuel : Nat) :=
  bindCall p (PublicCall.machine p.validator (fun _ => fuel))

def resumeAccess (r : Regs) : Event → Prop
  | .read x => x ∈ slots r ∨ x = sp r+8 ∨ x = sp r+8+4
  | .write .. => False

-- P's real exported entry takes the cut, pointer and length, in
-- that order. Project only after the return through the caller's LR.
def Observed (a : Image) (r : Regs) (v : View (args a r) o)
    (l : Log) (trail : List Event) (z : Option Outcome) :=
  ∃ u final, z = some (.done u (r 30) final) ∧ u 29 = r 29 ∧ u 31 = r 31 ∧
    trail <:+ final.events ∧
    (∃ mid, Grant.Published (args a r) (saved r l).events (Slot.load64 final.mem (sp r+8)) mid ∧
      Grant.Extends (resumeAccess r) mid final.events) ∧ Kept r u ∧
    (∀ x, x ∉ slots r → ¬(stack (args a r)).has x → ¬(output (args a r)).has x →
      ¬(packet (args a r)).has x → final.mem x = l.mem x) ∧
    (u 0).toNat = status (Slot.load64 final.mem (sp r+8)) ∧
    Tagged (args a r) (Slot.load64 final.mem (sp r+8)) ∧
    O2.Packet (store v l.mem) o (low (r 2)).toNat (low (r 0)).toNat
      ((u 0).toNat,store v final.mem)

-- Nothing below refers to the K block numbers or counting algorithm.
-- Any provider returning the same observation and frame can be used.
theorem consume {dest : Nat} {v : View (args a r) o} {f : Direct.Table Log} {body : Direct.Body Log}
    (sites : Sites a dest) (fit : Ready a r v) (found : f dest = some body)
    {t : Regs} {last : Log} {trail : List Event}
    (hit : body ((beforeCall r).set 30 (Direct.link (a.pc 9))) (saved r l) =
      some ({r:=t},Direct.link (a.pc 9),last))
    (zero : t 0 = 0) (ptr : t 31 = sp r)
    (history : trail <:+ last.events)
    (grant : Grant.Published (args a r) (saved r l).events (Slot.load64 last.mem (args a r 3)) last.events)
    (kept : Kept (args a r) t) (tag : Tagged (args a r) (Slot.load64 last.mem (args a r 3)))
    (frame : PublicCall.Exterior (args a r) (saved r l).mem last.mem)
    (law : O2.Packet (store v (saved r l).mem) o (n (args a r)) (k (args a r))
      (status (Slot.load64 last.mem (args a r 3)),store v last.mem)) :
    ∀ extra, Observed a r v l trail (invoke a f 0 r l (extra+17)) := by
  have call := Direct.invoke sites.site found hit
  have packet : O2.Packet (store v l.mem) o (low (r 2)).toNat (low (r 0)).toNat
      (status (Slot.load64 last.mem (sp r+8)),store v last.mem) := by
    rw [initial fit] at law
    simp only [n,k,show args a r 1 = low (r 2) from rfl,Calls.low_low] at law
    exact law
  refine link (fuel:=9) (rest:=1+7) (post:=Observed a r v l trail) (sites.entry f r l) ?_
  intro extra
  rw [show extra+(1+7)=extra+7+1 by omega]
  refine (congrArg (Observed a r v l trail) (call.2 (extra+7))).mpr ?_
  change Observed _ _ _ _ _ (invoke a f 10 t last (extra+7))
  rw [sites.finish _ _ _ _ zero]
  obtain ⟨fp,lr⟩ := intact fit frame
  let w := Slot.load64 last.mem (t 31+8)
  let mid := change (change (change t 8 w) 9 (w >>> 32)) 0 ((w >>> 32)+(low w <<< (0 : Nat)))
  let u := change (Wrapper.setPair mid last.mem (t 31+16) 29 30) 31 (t 31+32)
  have back : u 30 = r 30 := by
    change Slot.load64 last.mem (t 31+16+8) = _
    rw [ptr,lr]
  refine ⟨u,(Framed.read (Framed.read (Framed.read last (t 31+8)) (t 31+16))
    (t 31+16+8)),?_,?_,?_,?_,?_,?_,?_,?_,tag,?_⟩
  · rw [←back];rfl
  · change Slot.load64 last.mem (t 31+16) = _
    rw [ptr,fp]
  · change t 31+32 = _
    rw [ptr,sp,BitVec.sub_add_cancel]
  · exact Transfer.pair (Transfer.pair (Transfer.pair history _) _) _
  · refine ⟨last.events,grant,?_⟩
    simp only [Framed.read,ptr]
    repeat' first | exact Grant.refl _ | apply Grant.cons
    all_goals simp [resumeAccess,slots]
  · exact kept
  · intro x free st out pkt
    change last.mem x = _
    rw [frame _ st out pkt]
    simp only [slots,List.mem_cons,List.not_mem_nil,or_false,not_or] at free
    simp only [saved,Framed.save,Slot.put64]
    rw [Lap.frame _ _ _ _ free.2.2.2,Lap.frame _ _ _ _ free.2.2.1,
      Lap.frame _ _ _ _ free.2.1,Lap.frame _ _ _ _ free.1]
  · change ((w >>> (32 : Nat))+(low w <<< (0 : Nat))).toNat = status (Slot.load64 last.mem (sp r+8))
    rw [debit,show w = Slot.load64 last.mem (sp r+8) by unfold w;rw [ptr]]
  change O2.Packet _ _ _ _ ((((w >>> (32 : Nat))+(low w <<< (0 : Nat)))).toNat,store v last.mem)
  rw [debit,show w = Slot.load64 last.mem (sp r+8) by unfold w;rw [ptr]]
  exact packet

-- This proof is shared by both scalar and mixed instruction policies.
theorem accept {v : View (args a r) o} {body : Nat → Direct.Body Log}
    (sites : Sites a p.caller.base) (fit : Ready a r v)
    (covered : Returned.Covered body p (args a r) (saved r l)) :
    ∃ fuel, ∀ n extra, ∃ trail, Validated p (args a r) (saved r l) (body (n+fuel)) trail ∧
      Observed a r v l trail (invoke a (bindCall p (body (n+fuel))) 0 r l (extra+17)) := by
  obtain ⟨fuel,ok⟩ := project fit.layout v covered
  refine ⟨fuel,?_⟩
  intro extra
  obtain ⟨trail,access,allowed,t,last,ran,zero,ptr,history,kept,tag,frame,law⟩ := ok extra
  intro spare
  refine ⟨trail,access,?_⟩
  have found : bindCall p (body (extra+fuel)) p.caller.base = some (call p (body (extra+fuel))) := by
    simp [bindCall]
  refine consume (t:=t) (last:=last) sites fit found ?_ zero ptr history (allowed _ _ _ ran) kept tag frame law spare
  unfold call
  change PublicCall.executeAll p (body (extra+fuel)) ((beforeCall r).set 30 (Direct.link (a.pc 9))).r (saved r l)
    34 = _ at ran
  rw [ran];rfl

theorem installed {v : View (args a r) o}
    (sites : Sites a p.caller.base) (checked : PublicCall.Verified p)
    (blocks : Returned.Blocks p.validator) (outputs : Returned.Outputs p.validator)
    (fit : Ready a r v) (size : (low (r 0)).toNat ≤ (low (r 2)).toNat → (low (r 0)).toNat ≤ 63)
    (l : Log) :
    ∃ fuel, ∀ n extra, ∃ trail, Validation p (args a r) (saved r l) (n+fuel) trail ∧
      Observed a r v l trail (invoke a (lookup p (n+fuel)) 0 r l (extra+17)) := by
  have max : k (args a r) ≤ n (args a r) → k (args a r) ≤ 63 := by
    simp only [n,k,show args a r 1 = low (r 2) from rfl,Calls.low_low];exact size
  have small : ¬low (args a r 1) < low (args a r 2) → ¬63 < low (args a r 2) :=
    fun ok => Nat.not_lt.mpr (max (Nat.le_of_not_lt ok))
  exact accept sites fit (Returned.publicCall (l:=saved r l) checked blocks outputs fit.layout small)

namespace Example

-- Place a loan seven cells into a store with a sentinel. The length
-- varies across both sides of the SIMD threshold and the vector loop.
def request (n : Nat) : Regs := fun i =>
  if i == 0 then BitVec.ofNat 64 n else if i == 1 then 100
  else if i == 2 then BitVec.ofNat 64 (n+5)
  else if i == 29 then 0x1234567800000007
  else if i == 30 then 0xbadc0de000000099
  else if i == 31 then 4096 else 0

theorem start (n : Nat) : sp (request n) = 4064 := by
  unfold sp
  rw [show request n 31 = 4096 from rfl];decide

theorem cells (n : Nat) : slots (request n) = [4080,4084,4088,4092] := by
  rw [slots,start];decide

theorem ptr (a : Image) (n) : args a (request n) 0 = 100 := rfl
theorem out (a : Image) (n) : args a (request n) 3 = 4072 := by
  change sp (request n)+8 = _;rw [start];decide
theorem stackPtr (a : Image) (n) : args a (request n) 31 = 4064 := start n

variable {n : Nat}

theorem size (a : Image) (h : n ≤ 960) :
    (low (args a (request n) 1)).toNat = n+5 := by
  change (low (low (BitVec.ofNat 64 (n+5)))).toNat = _
  rw [Calls.low_low,Batch.low_nat,BitVec.toNat_ofNat]
  omega

def atSize (a : Image) (h : n ≤ 960) : View (args a (request n)) 7 where
  pos j := if 7 ≤ j ∧ j < 7+(n+5) then Envelope.addr 100 (j-7) else 92
  aligned j := by
    split
    · next bound =>
      unfold Envelope.addr
      rw [BitVec.toNat_add,BitVec.toNat_mul,BitVec.toNat_ofNat]
      change ((100+((j-7)%2^64 *4)%2^64)%2^64)%4 = 0
      omega
    · decide
  inside i hi := by
    rw [Transfer.n,size a h] at hi
    rw [ite_eq_left (by omega),Nat.add_sub_cancel_left];rfl
  outside j no := by
    rw [Transfer.n,size a h] at no
    rw [ite_eq_right (by omega)]
    simp only [Range.has,stack,output,packet,ptr,size a h,out,stackPtr]
    exact ⟨by decide,by decide,fun h => (by decide : ¬ (100 : Word).toNat ≤ (92 : Word).toNat) h.1⟩

theorem available (a : Image) (h : n ≤ 960) : Ready a (request n) (atSize a h) := by
  constructor
  · constructor
    · rw [Wrapper.Room,stackPtr];decide
    · rw [ptr,size a h];change 100+(n+5)*4 < 2^64;omega
    · rw [ptr,out];decide
    · rw [out];decide
    · right;right;right
      simp only [stack,stackPtr,packet,ptr,size a h]
      change 100+(n+5)*4 ≤ 4064-96;omega
    · simp only [Range.away,stack,stackPtr,output,out];decide
    · right;right;right
      simp only [output,out,packet,ptr,size a h]
      change 100+(n+5)*4 ≤ 4072;omega
  · change 4096%16 = 0 ∧ 128 ≤ (4096 : Nat);decide
  · intro j
    rw [cells]
    dsimp only [atSize]
    split
    · next bound =>
      have small : (Envelope.addr 100 (j-7)).toNat < 3960 := by
        have span := (Envelope.natural (base:=100) (n:=965) (i:=j-7) (by unfold Fits;decide)
          (by change j-7 < 965;omega)).2
        change _ + 4 ≤ 100+965*4 at span;omega
      change Envelope.addr 100 (j-7) ∉ [4080,4084,4088,4092]
      simp only [List.mem_cons,List.not_mem_nil,or_false,←BitVec.toNat_inj]
      change ¬(_ = 4080 ∨ _ = 4084 ∨ _ = 4088 ∨ _ = 4092)
      omega
    · change (92 : Word) ∉ [4080,4084,4088,4092];decide
  intro x hx
  rw [cells] at hx
  have lo : 4080 ≤ x.toNat := by
    simp only [List.mem_cons,List.not_mem_nil,or_false] at hx
    rcases hx with rfl|rfl|rfl|rfl <;> decide
  simp only [Range.has,stack,output,packet,ptr,size a h,out,stackPtr]
  change ¬(4064-96 ≤ x.toNat ∧ x.toNat+4 ≤ 4064-96+96) ∧
    ¬(4072 ≤ x.toNat ∧ x.toNat+4 ≤ 4072+8) ∧ ¬(100 ≤ x.toNat ∧ x.toNat+4 ≤ 100+(n+5)*4)
  omega

def caller := request 9
def view (a : Image) := atSize (n:=9) a (by decide)
theorem ready (a : Image) : Ready a caller (view a) := available a (by decide)

def long := request 257
def large (a : Image) := atSize (n:=257) a (by decide)
def sample : Log := ⟨Paths.input 600 false,[.read 104]⟩
theorem spread (a : Image) : Network.Supported (args a long) (saved long sample).mem := by
  apply Paths.separated (i:=0) (j:=1)
  · change 0 < 257;decide
  · change 1 < 257;decide
  change 0+4 ≤ 4;decide

end Example

def inspect (a : Image) (p : Mapped.Images) (m : Memory) :=
  let run := invoke a (lookup p 64) 0 Example.caller ⟨m,[]⟩ 17
  match run with
  | some (.done t pc l) =>
    if pc == Example.caller 30 && t 31 == 4096 && t 29 == Example.caller 29
    then some (t 0,l.mem 140) else none
  | _ => none

-- A provider can leave every packet value right and still clobber a
-- caller register. The selected register check observes that change.
def respects (a : Image) (p : Mapped.Images) :=
  match invoke a (lookup p 64) 0 Example.caller ⟨Framed.Example.ram,[]⟩ 17 with
  | some (.done t _ _) => [19,20,21,22].all (fun i => t i == Example.caller i)
  | _ => false

-- Force two SIMD groups, then a scalar suffix. The P ABI reorders
-- cut, pointer and extent. Check the returned values independently.
def wideRun (a : Image) (p : Mapped.Images) (bad : Nat) :=
  let r := Example.long
  let f := bindCall p (Network.body p.validator (Paths.lanes 99999) 1900)
  let m := Paths.input (if bad < 257 then bad else 600) false
  let edits := if bad < 257 then [1,1,1,1,1] else [2,256,1,1,2]
  match invoke a f 0 r ⟨m,[.read 104]⟩ 17 with
  | some (.done u dst l) =>
    dst == r 30 && u 29 == r 29 && u 31 == 4096 &&
    u 0 == (if bad < 257 then BitVec.ofNat 64 (bad+2) else 0) &&
    (List.range 5).map (fun i => l.mem (Paths.ptr (257+i))) == edits &&
    (List.range 257).all (fun i => l.mem (Paths.ptr i) == m (Paths.ptr i))
  | _ => false

-- Also drive the mixed provider below the cutoff, and with a cut
-- exceeding the loan. A wrong status conversion must be observable.
def mixedControls (a : Image) (p : Mapped.Images) :=
  let f := bindCall p (Network.body p.validator (Paths.lanes 17) 1900)
  let r := Example.request 63
  let m := Paths.input 600 true
  let run := fun b u => invoke b f 0 u ⟨m,[]⟩ 17
  let bad := change r 0 69
  match run a r, run a bad, run (Returned.Test.replace a 13 0x2a0803e0) bad with
  | some (.done x d l), some (.done y e t), some (.done z _ _) =>
    d == r 30 && e == r 30 && x 0 == 0 && y 0 == 1 && z 0 == 0 &&
    (List.range 68).all (fun i => t.mem (Paths.ptr i) == 2 &&
      l.mem (Paths.ptr i) == (if i == 65 then 65 else 2))
  | _,_,_ => false

def exampleRun (a : Image) (p : Mapped.Images) := inspect a p Framed.Example.ram
def badKey (a : Image) (p : Mapped.Images) := inspect a p (put Framed.Example.ram 116 5)

example : parse 0xd360fd09 = some (.high 9 8 32) := by decide
example : parse 0x8b284120 = some (.addUXTW 0 9 8 0) := by decide
example : parse 0x8b285520 = none := by decide
example : parse 0xd360fd1f = none := by decide
example : parse 0x18b284120 = none := by decide


-- Logical right shift, 32-bit input extension and modular addition.
private def sample : State := {r:=fun _ => 0xffffffffffffffff}
example : (applyOp sample (.high 8 9 63)).r 8 = 1 := by decide
example : (applyOp sample (.high 8 9 0)).r 8 = 0xffffffffffffffff := by decide
example : (applyOp sample (.addUXTW 8 8 9 4)).r 8 = 0xfffffffeF := by decide
example : (applyOp sample (.addUXTW 8 8 9 0)).r 8 = 0xfffffffe := by decide

end Submit

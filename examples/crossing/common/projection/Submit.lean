-- @ref LLP 0049.017.014#chunk-contracts
import Transfer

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

def provider (p : Mapped.Images) (fuel : Nat) : Direct.Body Log := fun s l => do
  let .done t link m ← Returned.live p s.r l fuel | none
  return ({r:=t},link,m)

def lookup (p : Mapped.Images) (fuel : Nat) : Direct.Table Log :=
  fun pc => if pc = ↑p.caller.base then some (provider p fuel) else none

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

theorem installed {v : View (args a r) o}
    (sites : Sites a p.caller.base) (checked : PublicCall.Verified p)
    (blocks : Returned.Blocks p.validator) (outputs : Returned.Outputs p.validator)
    (fit : Ready a r v) (size : (low (r 0)).toNat ≤ (low (r 2)).toNat → (low (r 0)).toNat ≤ 63)
    (l : Log) :
    ∃ fuel, ∀ n extra, ∃ trail, Validation p (args a r) (saved r l) (n+fuel) trail ∧
      Observed a r v l trail (invoke a (lookup p (n+fuel)) 0 r l (extra+17)) := by
  have max : k (args a r) ≤ n (args a r) → k (args a r) ≤ 63 := by
    simp only [n,k,show args a r 1 = low (r 2) from rfl,Calls.low_low];exact size
  obtain ⟨fuel,ok⟩ := transfer checked blocks outputs fit.layout v max (saved r l)
  refine ⟨fuel,?_⟩
  intro extra
  obtain ⟨trail,access,allowed,t,last,ran,zero,ptr,history,kept,tag,frame,law⟩ := ok extra
  intro spare
  refine ⟨trail,access,?_⟩
  have found : lookup p (extra+fuel) p.caller.base = some (provider p (extra+fuel)) := by
    simp [lookup]
  refine consume (t:=t) (last:=last) sites fit found ?_ zero ptr history (allowed _ _ _ ran) kept tag frame law spare
  unfold provider
  change Returned.live p ((beforeCall r).set 30 (Direct.link (a.pc 9))).r (saved r l)
    (extra+fuel) = _ at ran
  rw [ran];rfl

namespace Example

-- The cut, pointer and length differ. The P loan starts seven cells
-- into a larger store. Map other cells to a separate sentinel.
def caller : Regs := fun i => match i with
  | 0 => 9
  | 1 => 100
  | 2 => 14
  | 29 => 0x1234567800000007
  | 30 => 0xbadc0de000000099
  | 31 => 4096
  | _ => 0

theorem ptr (a : Image) : args a caller 0 = 100 := rfl
theorem size (a : Image) : args a caller 1 = 14 := rfl
theorem out (a : Image) : args a caller 3 = 4072 := rfl
theorem stackPtr (a : Image) : args a caller 31 = 4064 := rfl

def view (a : Image) : View (args a caller) 7 where
  pos j := if 7 ≤ j ∧ j < 21 then Envelope.addr 100 (j-7) else 92
  aligned j := by
    split
    · next bound =>
      have h : j-7 < 14 := by omega
      unfold Envelope.addr
      rw [BitVec.toNat_add,BitVec.toNat_mul,BitVec.toNat_ofNat]
      change ((100+((j-7)%2^64 *4)%2^64)%2^64)%4 = 0
      omega
    · decide
  inside i hi := by
    change i < 14 at hi
    rw [ite_eq_left (by omega),Nat.add_sub_cancel_left];rfl
  outside j no := by
    change j < 7 ∨ 7+14 ≤ j at no
    rw [ite_eq_right (by omega)]
    simp only [Range.has,stack,output,packet,ptr,size,out,stackPtr]
    decide

theorem ready (a : Image) : Ready a caller (view a) := by
  constructor
  · constructor
    all_goals simp only [Wrapper.Room,Range.away,stack,output,packet,ptr,size,out,stackPtr] <;> decide
  · decide
  · intro j
    dsimp only [view]
    split
    · next bound =>
      have lo : j-7 < 14 := by omega
      have small : (Envelope.addr 100 (j-7)).toNat < 156 := by
        have h := (Envelope.natural (base:=100) (n:=14) (i:=j-7) (by unfold Fits;decide) lo).2
        change _ + 4 ≤ 100+14*4 at h;omega
      change Envelope.addr 100 (j-7) ∉ [4080,4084,4088,4092]
      simp only [List.mem_cons,List.not_mem_nil,or_false,←BitVec.toNat_inj]
      change ¬(_ = 4080 ∨ _ = 4084 ∨ _ = 4088 ∨ _ = 4092)
      omega
    · unfold slots;decide
  intro x hx
  simp only [slots,List.mem_cons,List.not_mem_nil,or_false] at hx
  rcases hx with rfl|rfl|rfl|rfl <;> simp only [Range.has,stack,output,packet,ptr,size,out,stackPtr] <;> decide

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

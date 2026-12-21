-- @ref LLP 0049.017.014#chunk-contracts
import InstalledPair
namespace StageISA.Controls
open O2.ISA Example
set_option maxHeartbeats 2200000
set_option maxRecDepth 15000

-- Only one body is mapped. No payload is readable or writable.
def bare (a : Staging.Image) : Mem :=
  ⟨fun p => if 40000 ≤ p.toNat ∧ p.toNat < 40008 then some (some (.rw,()),0)
            else code p.toNat a⟩

def request (m : Mem) (n cap : Nat) :=
  (((left m).set 1 (uv (2^48+n))).set 3 (uv (2^44+cap))).set 9 777

def Bare (a : Staging.Image) :=
  (∀ i : Fin (words a).length, let p := loc (uv a.base) i
    p.toNat%4 = 0 ∧ (bare a).canExec p 4 ∧ (bare a).read32 p = (words a)[i]) ∧
  (bare a).cells 18432 = none ∧ (bare a).cells 32768 = none ∧
  (bare a).canRead 40000 8 ∧ (bare a).canWrite 40000 8

instance (a : Staging.Image) : Decidable (Bare a) := by unfold Bare; infer_instance

def First (a : Staging.Image) :=
  let m := bare a
  (m.cells 18432 = none ∧ m.cells 32768 = none) ∧
  (∀ b y, Sent a b (request m 7 8) y 1 none ∧
           Sent a b (request m 8 7) y 1 none) ∧
  ∃ t, Observed a (request m 0 0) t 1

theorem boundary {a} (ok : Checked a) (layout : Bare a) : First a := by
  let m := bare a
  have loaded : Loaded (words a) m (uv a.base) := fun i hi => layout.1 ⟨i,hi⟩
  have reply : m.canRead 40000 8 ∧ m.canWrite 40000 8 := layout.2.2.2
  have refused (n c) (bad : ¬accept (request m n c)) :
      ∃ t, Observed a (request m n c) t 0 := by
    have rights : Rights (request m n c) := ⟨reply.2,fun h => False.elim (bad h)⟩
    obtain ⟨t,out⟩ := installed ok rights loaded
    have flag := out.1.2.1
    rw [answer,ite_eq_right bad] at flag
    exact ⟨t,out,(out.1.1.fixed.read _ _).trans reply.1,flag⟩
  have test (n cap) : accept (request m n cap) ↔
      Staging.count (uv (2^48+n)) ≤ Staging.count (uv (2^44+cap)) ∧
        Staging.count (uv (2^48+n))%2 = 0 := Iff.rfl
  refine ⟨⟨layout.2.1,layout.2.2.1⟩,?_,?_⟩
  · intro b y
    obtain ⟨t,h⟩ := refused 7 8 (by rw [test]; decide)
    obtain ⟨u,k⟩ := refused 8 7 (by rw [test]; decide)
    exact ⟨.first t h,.first u k⟩
  have rights : Rights (request m 0 0) := by
    refine ⟨reply.2,?_⟩
    intro _ i h
    rw [show len (request m 0 0) = 0 from (by decide : Staging.count (uv (2^48+0)) = 0)] at h
    omega
  obtain ⟨t,out⟩ := installed ok rights loaded
  have yes : accept (request m 0 0) := (test 0 0).mpr (by decide)
  exact ⟨t,out,(out.1.1.fixed.read _ _).trans reply.1,out.1.2.1.trans (ite_eq_left yes)⟩

theorem firstCalls : First WideFeed.image ∧ First SplitFeed.image :=
  ⟨boundary InstalledPair.single (by decide),boundary InstalledPair.paired (by decide)⟩

theorem length {a b x y n p} (h : Sent a b x y n p) (ok : p ≠ none) :
    Exact x y n := by
  cases h with
  | first | second => exact False.elim (ok rfl)
  | both size _ _ _ _ _ => exact size

-- Even a client offering no lengths for the old views can only
-- receive complete active arrays. Each read is granted by Sent.both.
theorem complete {a b x y n p} (h : Sent a b x y n p) :
    ∀ v, p = some v → v.incoming.size = 32*n ∧ v.across.size = 32*n := by
  cases h with
  | first | second => intro _ eq; cases eq
  | both =>
    intro _ eq
    cases eq
    simp [extract,Staging.bytes,ByteArray.size]

theorem wrongLength (m : Mem) (a b : Staging.Image) (p : Publication.Pair) :
    ¬ Sent a b (left m) (right m 8) 2 (some p) := by
  intro bad
  have size := length bad (by simp)
  exact (by decide : 4*8 ≠ 32*2) size.1

#print axioms complete
#print axioms firstCalls
#print axioms wrongLength

-- Controls use the external fetcher and CPU evaluator. Never install
-- the edits in a native program. 48 is a test limit for four iterations.
def walk (s : CPU) : Nat → CPU
  | 0 => s
  | n+1 =>
    if s.pc = 144 ∨ s.status ≠ .Running then s else
    match Arm64.CpuProgram.fetchMem ({} : Program) s.mem s.pc with
    | none => s
    | some op => walk (Arm64.execInstPure op s) n

def hole (m : Mem) (i : Nat) : Mem :=
  ⟨fun p => if p.toNat = i then none else m.cells p⟩

def run (a : Staging.Image) (src : Publication.Pair) (lost := 0) (cap := 8) :=
  let m := hole (image a a src) lost
  walk ((request m 8 cap).place default (uv a.base)) 48

def good (s : CPU) (v : U) :=
  s.pc == 144 && s.status == .Running && s.regs.read 0 == 0 && s.sp == 4096 &&
    s.mem.read64 40000 == v

def shift (a : Staging.Image) :=
  let off := if a.pair then 65536 else 1024
  {a with words := a.words.set 6 (a.words[6]!+off)}

def edit (a : Staging.Image) :=
  let src : Publication.Pair := ⟨⟨Array.replicate 32 33⟩,.empty⟩
  let s := run a src
  let changed := run (shift a) src
  let other := if a.pair then WideFeed.image else SplitFeed.image
  let missing := {a with words := a.words.set 16 a.words[17]!}
  let prior := walk ((left (image other missing src)).place default (uv other.base)) 48
  let stale := walk ((right prior.mem 7).place default (uv missing.base)) 48
  good s 1 && (a.pair || s.regs.read 9 == 777) &&
    s.mem.read8 32768 == 33 && s.mem.read8 32800 == 13 &&
    good changed 1 && changed.mem.read8 32768 == 13 && changed.mem.read8 32800 == 33 &&
    good (run a src 0 7) 0 && good prior 1 && good stale 1 &&
    (run a src 18463).status == .Exception "permission fault" &&
    (run a src 32799).status == .Exception "permission fault" &&
    (run a src 40007).status == .Exception "permission fault"

#guard edit WideFeed.image
#guard edit SplitFeed.image

-- The two functions differ in the last use. Select the second one
-- after a cache miss. Mutate each half of the fetched result in turn.
open LaserP.Settlement Receipt OneRow in
def cold (a b : Staging.Image) : Bool := Id.run do
  let frame := fun i => ByteArray.mk #[0,1,0,0, 0,0,0,0, 3,0,0,0, 0,0,0,0, 0,1,i]
  let input : Observe.Request := ⟨OneRow.request.isa,ByteArray.mk #[2,0,0,0] ++ frame 2 ++ frame 255⟩
  let env : Tickets := fun _ => ⟨input,1,513⟩
  let front := ByteArray.mk (#[4] ++ Array.replicate 63 0)
  let back := Arm.Instance.answer.extract 64 128
  let data := front ++ back
  let some rebuilt := Delta.update prev input data | return false
  let src := Publication.splitPair 1 back
  let m := image a b src
  let t := walk ((left m).place default (uv a.base)) 48
  let u := walk ((right t.mem 8).place default (uv b.base)) 48
  let pair := extract (left m) (right m 8) 1 u.mem
  let checkAt := fun keys p =>
    judge (Receipt.check keys) retained (reply prev keys ⟨9,⟨0,2⟩,some data,p⟩)
  let zero := ByteArray.mk (Array.replicate 32 0)
  return good t 1 && good u 1 && input != prev.key && rebuilt.stats.exactHit == 0 &&
    checkAt env pair == .commit &&
    checkAt env {pair with incoming := zero} == .refuse &&
    checkAt env {pair with across := pair.incoming} == .refuse &&
    checkAt (fun _ => ⟨input,0,513⟩) pair == .refuse

#guard cold WideFeed.image SplitFeed.image
#guard cold SplitFeed.image WideFeed.image

end StageISA.Controls

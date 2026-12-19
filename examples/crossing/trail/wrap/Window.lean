-- @ref LLP 0049.017.011#following-the-outer-call
import CallAt
namespace Dispatch
open ArmBlock ArmBlock.Link Laser.Portable Laser.Portable.Compose
open Sequence Trail Trail.Feed Trail.Feed.Charge Settle
set_option maxHeartbeats 4000000
set_option maxRecDepth 8192

def Request.area (r : Request) (q : Nat) :=
  (∃ x, r.m q = some x) ∨ (r.a.ptr ≤ q ∧ q%4 = 0 ∧ q+4 ≤ r.a.ptr+4*r.a.cap) ∨
  q = r.cell ∨ q = r.cell+4 ∨ q = r.cell+8

def freeOf (p : Provider) (q n : Nat) :=
  apart q n p.binding.caller.origin p.binding.caller.bytes ∧
  ∀ a ∈ p.binding.entries, apart q n a.origin a.bytes

-- These are external placement conditions. The receipt and its two
-- scalar accesses are internal and receive their rights below.
structure Placed (r : Request) (p : Provider) (origin : Nat) : Prop where
  aligned : r.base%16 = 0
  fit : r.base + 64 < 18446744073709551616
  out : r.dst%8 = 0 ∧ r.dst+8 ≤ 18446744073709551616
  ptr : r.a.ptr < 18446744073709551616
  views : Areas r.a
  loan : apart r.a.ptr (4*r.a.cap) r.base 64 ∧ apart r.a.ptr (4*r.a.cap) r.dst 8
  src : apart r.a.src (4*r.a.len) r.base 64 ∧ apart r.a.src (4*r.a.len) r.dst 8
  result : apart r.dst 8 r.base 64
  outsideStack : ∀ q x, r.m q = some x → apart q 4 r.base 64
  outer : ∀ q, r.area q → apart q 4 origin 64
  separate : Separated p.binding.caller p.binding.entries r.base (r.base+16) r.area
  stackCode : freeOf p r.base 64 ∧ apart r.base 64 origin 64
  outputCode : freeOf p r.dst 8 ∧ apart r.dst 8 origin 64
  dataCode : freeOf p r.a.ptr (4*r.a.cap) ∧ apart r.a.ptr (4*r.a.cap) origin 64
  text : origin%16 = 0 ∧ origin+64 < 18446744073709551616

-- A machine result can be projected back to the K world only after
-- hiding private storage. Nothing is promised about its physical erasure.
def release (r : Request) (m : Memory) : Memory := fun q =>
  if q < r.base ∨ r.base+64 ≤ q then m q else none

structure Returned (r : Request) (w : Writes) (live price : Nat) (u : Cpu) : Prop where
  low : u.mem r.cell = some live
  high : u.mem (r.cell+8) = some price
  words : live < 4294967296 ∧ price < 4294967296
  inside : Wide.inside r.a.ptr r.a.cap w = true
  outside : ∀ q, q < r.base ∨ r.base+64 ≤ q → u.mem q = applyWrites r.m w q

theorem expose {r p origin w live price u} (place : Placed r p origin)
    (got : Returned r w live price u) (y : Nat) :
    release r (outMem u.mem r.dst y) = outMem (applyWrites r.m w) r.dst y := by
  have h := place.result
  have l := place.loan.1
  unfold apart at h l
  funext q
  by_cases external : q < r.base ∨ r.base+64 ≤ q
  · simp [release,external,outMem,Wide.publish,Edit.replay,Edit.pairW,applyWrites,update,
          got.outside q external]
  have absent : r.m q = none := by
    cases e : r.m q with
    | none => rfl
    | some v => have := place.outsideStack q v e; unfold apart at this; omega
  have empty := confinement got.inside q 0 (by omega) r.m
  have away := Wide.untouched ⟨0,applyWrites r.m w,r.dst⟩ y q
    (by change q < r.dst ∨ r.dst+8 ≤ q; omega)
  rw [release,ite_eq_right external]
  exact (away.trans (empty.trans absent)).symm

def inner (p : Provider) (r : Request) (s : State) (u : Cpu) (w : Writes) :=
  Recorded p.binding.caller p.binding.entries r.base r.area ⟨s,r.m,r.base+16,none⟩ u [w,[]]

-- All view and publication obligations follow from external storage,
-- frame separation, the real entry registers and the selected provider.
theorem runInner (p : Provider) (r : Request) (origin flag : Nat) (s : State)
    (place : Placed r p origin) (input : accessible r.a r.m r.n)
    (arg : args r.a (r.env p) s) (count : W (s.r 4) = r.n) (link : ReturnLink s) :
    ∃ u i j w k price, inner p r s u w ∧ Returned r w j price u ∧
      sourceAt r flag w (pack i j) j price [k,3*j+5] ∧
      Reusable r.a u.mem r.cell j := by
  letI := p.binding
  letI := p.sites
  letI := p.readerOK
  letI := p.path
  have frame := place.fit
  have align := place.aligned
  have src := place.src.1
  have dst := place.loan.1
  have off (q n : Nat) (lo : r.base ≤ q) (hi : q+n ≤ r.base+64) : offCode q n := by
    have x := place.stackCode.1.2 writer Sites.calls.2.2.1
    have y := place.stackCode.1.2 reader Sites.calls.2.2.2.1
    unfold apart at x y
    exact ⟨by omega,by omega⟩
  unfold apart at src dst
  have slot : Slot (r.env p) := by
    refine ⟨rfl,?_,?_,off _ _ ?_ ?_⟩
    all_goals simp only [Request.env,Request.cell]; omega
  have loans : Loans r.a (r.env p) := by
    refine ⟨place.views,fun _ => ?_,fun _ => ?_,fun _ => ?_⟩
    · simp only [Request.env,Request.cell]; omega
    · simp only [Request.env,Request.cell]; omega
    · exact ⟨place.dataCode.1.2 writer Sites.calls.2.2.1,
             place.dataCode.1.2 reader Sites.calls.2.2.2.1⟩
  have other : ConsumerSlot r.a (r.env p) (r.cell+8) := by
    refine ⟨?_,?_,off _ _ ?_ ?_,fun _ => ?_,fun _ => ?_,?_⟩
    all_goals simp only [Request.env,Request.cell]; omega
  have slots : r.area r.cell ∧ r.area (r.cell+4) ∧ r.area (r.cell+8) := by
    simp [Request.area]
  obtain ⟨i,j,k,w,xs,v,_,u,limit,_,_,params,n,small,ok,primed,_,_,_,recorded,
          last,saved,inside,again,_⟩ :=
    through arg count link align place.ptr
      (by simp only [Request.env,Request.cell]; omega) slot loans other input place.separate
      (fun _ _ h => .inl ⟨_,h⟩) (fun _ a b c => .inr (.inl ⟨a,b,c⟩)) slots
  have price := Fare.bounded xs j
  have cap := input.2.1
  refine ⟨u,i,j,w,k,Fare.total xs j,recorded,?_,
    sourceOk p r flag input place.views limit small params n ok primed,again⟩
  refine ⟨?_,?_,⟨by omega,by omega⟩,inside,?_⟩
  · rw [last]; exact saved.2.1
  · rw [last]; exact saved.1
  intro q external
  rw [last]
  have away : q < r.cell ∨ r.cell+8 ≤ q := by unfold Request.cell; omega
  have nq : q ≠ r.cell+8 := by unfold Request.cell; omega
  simp only [Feed.receipt,update,show (r.env p).output = r.cell by rfl,ite_eq_right nq]
  exact Wide.untouched (Edit.replay (r.env p) w) (pack i j) q away

end Dispatch

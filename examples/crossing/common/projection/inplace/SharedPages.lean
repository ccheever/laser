-- @ref LLP 0049.017.014#chunk-contracts
import InPlaceLayout
import InPlaceLoan

namespace InPlace
open ReaderISA ReaderISA.Sample O2.ISA LaserP.Settlement
set_option maxHeartbeats 2000000

def pair : Layout := ⟨24576,28672,1,uv 40000⟩

theorem ready (t : Arm.S) : Ready pair t (memory t) :=
  ⟨rights t (.inl rfl),rights t (.inr rfl),by decide,by decide,
    fun _ h => apart h,((same t).write _ _).trans (by decide),
    ((same t).read _ _).trans (by decide)⟩

def callAt (m : Mem) (id : Nat) (want : U) (index : I) : K :=
  ⟨⟨fun r => match r.toNat with
    | 0 => 24576
    | 1 | 3 => 0xffffffff00000008
    | 2 => 28672
    | 4 => uv id
    | 5 => want
    | 6 => widen index
    | 7 => 40000
    | 30 => 65536
    | _ => 91⟩,4096,Arm64.PState.zero,m⟩

def Client (c : Split.Caller) (a : IndexRead.Code) (t : Arm.S) (tab : Pins.Table) :=
  ∀ m, Ready pair t m → Split.Mapped c a m →
    ∀ id, id ∈ tab.names 0 → ∀ index,
    (∀ want, let s := callAt m id want index
             s.x 4 ≠ 0 ∧ 0 < tab.heap.held 0 ∧ Will c a pair t s (request (snapshot t) s)) ∧
    Will c a pair t (callAt m id (uv seed) index) miss

theorem client {c a t rep} (f : Split.Front c a) (proof : Checked a)
    (history : Retained (snapshot t) rep) :
    Client c a t (after (snapshot t) rep) := by
  obtain ⟨valid,_,owner,_,_,_,gone⟩ := history
  intro m ok installed id member i
  have loan (want : U) : Loan (after (snapshot t) rep) 0 id pair t (callAt m id want i) := by
    have eight : 4 * (low 0xffffffff00000008).toNat = 32*1 := by decide
    refine ⟨valid,member,rfl,?_,ok,rfl,rfl,eight,eight,rfl⟩
    intro sn h
    rw [Option.some.inj (h.symm.trans owner)]
    rfl
  constructor
  · intro want
    have use := InPlace.pinned f proof installed (loan want) owner
    exact ⟨use.1,use.2.1,use.2.2.1⟩
  exact (InPlace.pinned f proof installed (loan (uv seed)) owner).2.2.2 (gone 0)

open Arm.Instance

def EndToEnd :=
  ∃ t, Arm.Reaches Arm.image 0x9d4 s 0xfa0 t ∧ Arm.Graph.Solved q s 24576 28672 t ∧
    Published t (memory t) ∧ Ready pair t (memory t) ∧
    Split.Mapped Split.indexed IndexRead.indexed (memory t) ∧
    Split.Mapped Split.unfolded IndexRead.unfolded (memory t) ∧
    Split.Mapped Split.swap IndexRead.unfolded (memory t) ∧
    Split.Mapped Split.forked IndexRead.unfolded (memory t) ∧
    ∀ replacement, let tab := after (snapshot t) replacement
      Retained (snapshot t) replacement ∧
      Client Split.indexed IndexRead.indexed t tab ∧ Client Split.unfolded IndexRead.unfolded t tab ∧
      Client Split.swap IndexRead.unfolded t tab ∧ Client Split.forked IndexRead.unfolded t tab

theorem linked : EndToEnd := by
  obtain ⟨t,path,ok,publish⟩ := publication
  have posted := publish _ (ready t).first (ready t).second
  have mapped {c a} (h : Site c a) : Split.Mapped c a (memory t) :=
    ⟨(same t).loaded _ (fun j hj => h.1 ⟨j,hj⟩),(same t).loaded _ (fun j hj => h.2 ⟨j,hj⟩)⟩
  refine ⟨t,path,ok,posted,ready t,mapped present.1,mapped present.2,
    mapped alternatives.1,mapped alternatives.2,?_⟩
  intro replacement
  have history := held posted replacement
  exact ⟨history,client forward Images.scaled history,client backward Images.separate history,
    client rescheduled Images.separate history,client branched Images.separate history⟩

#print axioms linked
end InPlace

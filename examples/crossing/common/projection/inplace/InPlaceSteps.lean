-- @ref LLP 0049.017.014#chunk-contracts
import SharedPages

namespace InPlace
open O2.ISA ReaderISA ReaderISA.Sample LaserP.Settlement
set_option maxHeartbeats 1900000

-- Host supplies fresh arguments between calls. Keep exactly the preceding
-- memory, including the stale reply, and both linked code images.
def Step (c : Split.Caller) (a : IndexRead.Code) (t : Arm.S)
    (m : Mem) (want : U) (i : I) (v : U) (q : CPU) (prog : Program) (u : CPU) :=
  let s := callAt m (seed+1) want i
  Path prog (s.place q (uv c.base)) u ∧ Split.Exit c a s v q u ∧ Ready pair t u.mem

variable {c a t m want i v}

theorem next (ok : Will c a pair t (callAt m (seed+1) want i) v) (q : CPU) (prog : Program) :
    ∃ u, Step c a t m want i v q prog u ∧ Stable m u.mem := by
  obtain ⟨u,path,done,ready⟩ := (ok q prog).1
  refine ⟨u,⟨path,done,ready⟩,?_⟩
  obtain ⟨_,rfl,_,_,_,_,_,stable,_,_⟩ := done
  exact stable

theorem moves {m m' : Mem} (h : Split.Mapped c a m) (stable : Stable m m') :
    Split.Mapped c a m' := ⟨stable.loaded _ h.1,stable.loaded _ h.2⟩

def reply (t : Arm.S) (m : Mem) (index : I) :=
  request (snapshot t) (callAt m (seed+1) (uv (seed+1)) index)

theorem consecutive (published : Published t (memory t)) (replacement : Snapshot)
    (q : CPU) (prog : Program) :
    ∃ u v w, Step Split.indexed IndexRead.indexed t (memory t) (uv (seed+1)) 0
        (reply t (memory t) 0) q prog u ∧
      Step Split.unfolded IndexRead.unfolded t u.mem (uv seed) 8 miss u prog v ∧
      Step Split.indexed IndexRead.indexed t v.mem (uv (seed+1)) 8 (reply t v.mem 8) v prog w := by
  have history := held published replacement
  have member := (live (snapshot t) replacement)
  have l := client forward Images.scaled history
  have r := client backward Images.separate history
  have maps {b a} (h : Site b a) : Split.Mapped b a (memory t) :=
    ⟨(same t).loaded _ (fun j hj => h.1 ⟨j,hj⟩),(same t).loaded _ (fun j hj => h.2 ⟨j,hj⟩)⟩
  obtain ⟨u,one,left⟩ := next ((l _ (ready t) (maps present.1) _ member 0).1 (uv (seed+1))).2.2 q prog
  obtain ⟨v,two,right⟩ := next (r _ one.2.2 (moves (maps present.2) left) _ member 8).2 u prog
  have mapped := moves (maps present.1) (left.next right)
  obtain ⟨w,three,_⟩ := next ((l _ two.2.2 mapped _ member 8).1 (uv (seed+1))).2.2 v prog
  exact ⟨u,v,w,one,two,three⟩

#print axioms consecutive
end InPlace

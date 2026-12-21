-- @ref LLP 0049.017.014#chunk-contracts
import StagePair

-- A publication observation has no notion of copies or physical layout.
-- A supplier still owes its own progress, ownership and effect proofs.
namespace StageISA.Policy
open O2.ISA Arm Arm.Graph Arm.Forward Receipt LaserP.Settlement

abbrev Supply := Option Publication.Pair → Prop

structure Provides (send : Supply) (ready : Prop) (src : Publication.Pair) : Prop where
  existsResult : ∃ p, send p
  exactResult : ∀ p, send p → (ready ∧ p = some src) ∨ (¬ready ∧ p = none)

theorem provide {a b x y v src old n}
    (one : Checked a) (two : Checked b) (r : Represents x.mem v.mem)
    (loan : Twin.Loan (regs x) (regs y) v src old) (first : Available a x (32*n))
    (later : accept x → x.mem = y.mem ∧ Available b y (32*n))
    (hi : src.incoming.size = 32*n) (ha : src.across.size = 32*n) :
    Provides (Sent a b x y n) (accept x ∧ accept y) src := by
  have witness := pair one two r loan first later hi ha
  refine ⟨⟨_,witness⟩,?_⟩
  intro p h
  rw [Sent.unique h witness]
  split
  · exact .inl ⟨by assumption,rfl⟩
  exact .inr ⟨by assumption,rfl⟩

-- Every admissible result feeds the decision, including any refusal by a
-- worker invocation satisfying Ultra's installed producer theorem.
def Decision (keys : Tickets) (prev : Delta.Saved) (slot : Slot) (ticket passes : Nat)
    (candidate : Option ByteArray) (exit : Int) (src : Publication.Pair)
    (ready : Prop) (p : Option Publication.Pair) :=
  let item := fun data => reply prev keys ⟨ticket,⟨exit,passes⟩,candidate,data⟩
  let next := Attempt.commit (Receipt.check keys) slot item p
  (¬ready ∧ p = none ∧ next = slot) ∨
    (ready ∧ p = some src ∧ next = release (Receipt.check keys) slot (item src) ∧
      DeliveryLaw.Result keys prev slot ⟨ticket,⟨exit,passes⟩,candidate,src⟩ src)

def Through (program : Image) :=
  ∀ (q : Plan) (s : S) (inc aft : Nat) (_ : Valid q) (_ : inputs q)
    (_ : q.pcs ≠ []) (_ : Entry q s) (_ : Buffers q s inc aft),
    ∃ t, Reaches program 0x9d4 s 0xfa0 t ∧ Solved q s inc aft t ∧
      ∀ (keys : Tickets) (prev : Delta.Saved) (slot : Slot) (ticket : Nat)
        (xs ys : List Decode.Input) (candidate : Option ByteArray) (exit : Int)
        (_ : Observe.decode (keys ticket).input = some (xs++q.p::ys))
        (_ : (keys ticket).index = xs.length)
        (_ : (keys ticket).budget = q.pcs.length*512+1)
        (send : Supply) (ready : Prop) (_ : Provides send ready (arrays t inc aft q.pcs.length)),
        (∃ p, send p) ∧ ∀ p, send p →
          Decision keys prev slot ticket (t.r 24) candidate exit (arrays t inc aft q.pcs.length) ready p

theorem through {program} (settles : Settles program) : Through program := by
  intro q s inc aft valid wf ne entry buffers
  obtain ⟨t,path,solved,go⟩ := settles q s inc aft valid wf ne entry buffers
  refine ⟨t,path,solved,?_⟩
  intro keys prev slot ticket xs ys candidate exit parsed index budget send ready supplier
  refine ⟨supplier.existsResult,?_⟩
  intro p hp
  rcases supplier.exactResult p hp with ⟨yes,rfl⟩ | ⟨no,rfl⟩
  · refine .inr ⟨yes,rfl,rfl,?_⟩
    let src := arrays t inc aft q.pcs.length
    let r : Offer := ⟨ticket,⟨exit,t.r 24⟩,candidate,src⟩
    have can := go keys prev slot ticket xs ys candidate exit src parsed index budget
    change DeliveryLaw.Result keys prev slot r src
    unfold DeliveryLaw.Result
    split
    · next ok =>
      obtain ⟨valid,latest,pending⟩ := (decision keys prev slot r).mp
        (can.mpr ⟨ok.1,ok.2.1,rfl,ok.2.2⟩)
      have ack := fun later => Receipt.recover keys prev slot r later valid latest pending
      exact ⟨(ack prev).1,fun later => (ack later).2⟩
    · next bad =>
      apply ite_eq_right
      intro voted
      obtain ⟨zero,verified,_,fresh⟩ := can.mp voted
      exact bad ⟨zero,verified,fresh⟩
  exact .inl ⟨no,rfl,rfl⟩

theorem original : Through Arm.image := through originalReceipt

#print axioms original
#print axioms provide

end StageISA.Policy

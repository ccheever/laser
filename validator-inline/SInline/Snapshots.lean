import SInline.ReadSupport
import Validator.Showcase.FragmentV1Rules.Paths

/-!
[inferred] Snapshot destinations are fresh relative to every caller expression
in the argument list. Later arguments therefore observe the original caller
values even though snapshots execute sequentially in the caller's frame.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve left-to-right argument snapshots without copy-in/out for aliases.
-/
namespace SInline.Snapshots
open Validator Showcase.FragmentV1 Hoare Hoare.Symbolic

structure Item where
  name : Name
  expression : Expr
  value : Value

def code (items : List Item) : Stmt := block (items.map fun i => .assign i.name i.expression)

def codeWith (items : List Item) (tail : Stmt) : Stmt :=
  items.foldr (fun item rest => .seq (.assign item.name item.expression) rest) tail

theorem execute (p : Program) (a : EntryInput) (initial c : Config) (items : List Item)
    (names : List Name) (included : ∀ i ∈ items, i.name ∈ names)
    (frame : c.frame = initial.frame) (distinct : CellDistinct initial.frame)
    (unchanged : ∀ n, n ∉ names → c.frame.read c.state n = initial.frame.read initial.state n)
    (fresh : ∀ i ∈ items, ∀ n ∈ ReadSupport.used i.expression, n ∉ names)
    (unique : (items.map Item.name).Nodup)
    (values : ∀ i ∈ items, Showcase.FragmentV1.eval initial.frame initial.state i.expression = .ok i.value)
    (typed : ∀ i ∈ items, ∃ b, initial.frame.binding i.name = .ok b ∧ b.decl.ty.accepts i.value = true) :
    ∃ final, Checked p a (code items) c .normal [] final ∧ final.frame = c.frame ∧
      (∀ i ∈ items, final.frame.read final.state i.name = .ok i.value) ∧
      (∀ n, n ∉ items.map Item.name → final.frame.read final.state n = c.frame.read c.state n) ∧
      final.state.mem = c.state.mem ∧ final.state.initialized = c.state.initialized ∧
      final.state.accesses = c.state.accesses := by
  induction items generalizing c with
  | nil =>
    exact ⟨c,checked_skip p a c,rfl,by simp,by intros; rfl,rfl,rfl,rfl⟩
  | cons item items ih =>
    have member : item ∈ item :: items := by simp
    obtain ⟨binding,bound,accepted⟩ := typed item member
    have eval : Showcase.FragmentV1.eval c.frame c.state item.expression = .ok item.value := by
      apply ReadSupport.eval (f := initial.frame) (s := initial.state)
        (g := c.frame) (t := c.state) (fun _ => by rw [frame]; exact .refl _) item.expression
        (fun n hn v hv => by rw [unchanged n (fresh item member n hn)]; exact hv)
        item.value (values item member)
    let next : Config := { c with state := c.state.setCell binding.cell item.value }
    have written : c.frame.write c.state item.name item.value = .ok next.state := by
      simp only [Frame.write,frame,bound,accepted,↓reduceIte,Bind.bind,Except.bind]
      rfl
    have namesUnique : item.name ∉ items.map Item.name ∧ (items.map Item.name).Nodup := by
      simpa only [List.map_cons,List.nodup_cons] using unique
    have source : ∀ n, n ∉ names → next.frame.read next.state n = initial.frame.read initial.state n := by
      intro n hn
      have neq : n ≠ item.name := by intro eq; subst n; exact hn (included item member)
      rw [read_setCell_other (by simpa only [next,frame] using distinct) (by simpa only [next,frame] using bound) neq]
      exact unchanged n hn
    obtain ⟨final,path,frame',assigned,kept,memory,initialized,accesses⟩ := ih next
      (fun i hi => included i (by simp [hi])) frame source
      (fun i hi => fresh i (by simp [hi])) namesUnique.2
      (fun i hi => values i (by simp [hi])) (fun i hi => typed i (by simp [hi]))
    refine ⟨final,?_,frame',?_,?_,memory,initialized,accesses⟩
    · change Checked p a (.seq (.assign item.name item.expression) (code items)) c .normal [] final
      apply checked_seq (checked_assign p a {c with todo := .stmt (code items) :: c.todo} eval written)
      exact path
    · intro i hi
      rcases List.mem_cons.mp hi with rfl | hi
      · rw [kept i.name namesUnique.1]
        exact read_setCell_same (by simpa only [next,frame] using bound)
      · exact assigned i hi
    · intro n hn
      have parts : n ≠ item.name ∧ n ∉ items.map Item.name := by
        simpa only [List.map_cons,List.mem_cons,not_or] using hn
      rw [kept n parts.2]
      exact read_setCell_other (by simpa only [next,frame] using distinct)
        (by simpa only [next,frame] using bound) parts.1

#print axioms execute

/-- Unlike a closed block, this prefix stops immediately before an arbitrary
caller continuation. It therefore matches the inliner's exact emitted syntax. -/
theorem setup_prefix (p : Program) (a : EntryInput) (initial c : Config) (items : List Item)
    (names : List Name) (tail : Stmt) (included : ∀ i ∈ items, i.name ∈ names)
    (frame : c.frame = initial.frame) (distinct : CellDistinct initial.frame)
    (unchanged : ∀ n, n ∉ names → c.frame.read c.state n = initial.frame.read initial.state n)
    (fresh : ∀ i ∈ items, ∀ n ∈ ReadSupport.used i.expression, n ∉ names)
    (unique : (items.map Item.name).Nodup)
    (values : ∀ i ∈ items, Showcase.FragmentV1.eval initial.frame initial.state i.expression = .ok i.value)
    (typed : ∀ i ∈ items, ∃ b, initial.frame.binding i.name = .ok b ∧ b.decl.ty.accepts i.value = true) :
    ∃ final : Config,
      Steps p (2*items.length) {c with todo := .stmt (codeWith items tail)::c.todo}
        {final with todo := .stmt tail::c.todo} ∧
      AccessSafe p a (2*items.length) {c with todo := .stmt (codeWith items tail)::c.todo} ∧
      final.frame = c.frame ∧ final.todo = c.todo ∧ final.callers = c.callers ∧
      (∀ i ∈ items, final.frame.read final.state i.name = .ok i.value) ∧
      (∀ n, n ∉ items.map Item.name → final.frame.read final.state n = c.frame.read c.state n) ∧
      final.state.mem = c.state.mem ∧ final.state.initialized = c.state.initialized ∧
      final.state.accesses = c.state.accesses ∧ LocalEffect c.frame [] c.state final.state := by
  induction items generalizing c with
  | nil =>
    exact ⟨c,.refl _,trivial,rfl,rfl,rfl,by simp,by intros; rfl,rfl,rfl,rfl,LocalEffect.refl _ _ _⟩
  | cons item items ih =>
    have member : item ∈ item :: items := by simp
    obtain ⟨binding,bound,accepted⟩ := typed item member
    have eval : Showcase.FragmentV1.eval c.frame c.state item.expression = .ok item.value := by
      apply ReadSupport.eval (f := initial.frame) (s := initial.state)
        (g := c.frame) (t := c.state) (fun _ => by rw [frame]; exact .refl _) item.expression
        (fun n hn v hv => by rw [unchanged n (fresh item member n hn)]; exact hv)
        item.value (values item member)
    let next : Config := {c with state := c.state.setCell binding.cell item.value}
    have written : c.frame.write c.state item.name item.value = .ok next.state := by
      simp only [Frame.write,frame,bound,accepted,↓reduceIte,Bind.bind,Except.bind]
      rfl
    have namesUnique : item.name ∉ items.map Item.name ∧ (items.map Item.name).Nodup := by
      simpa only [List.map_cons,List.nodup_cons] using unique
    have source : ∀ n, n ∉ names → next.frame.read next.state n = initial.frame.read initial.state n := by
      intro n hn
      have neq : n ≠ item.name := by intro eq; subst n; exact hn (included item member)
      rw [read_setCell_other (by simpa only [next,frame] using distinct)
        (by simpa only [next,frame] using bound) neq]
      exact unchanged n hn
    obtain ⟨final,path,safe,frame',rest,scope,assigned,kept,memory,initialized,accesses,effect⟩ := ih next
      (fun i hi => included i (by simp [hi])) frame source
      (fun i hi => fresh i (by simp [hi])) namesUnique.2
      (fun i hi => values i (by simp [hi])) (fun i hi => typed i (by simp [hi]))
    have first : step p {c with todo := .stmt (codeWith (item::items) tail)::c.todo} =
        .next {c with todo := .stmt (.assign item.name item.expression)::.stmt (codeWith items tail)::c.todo} := rfl
    have second : step p {c with todo := .stmt (.assign item.name item.expression)::.stmt (codeWith items tail)::c.todo} =
        .next {next with todo := .stmt (codeWith items tail)::c.todo} := by
      simp only [step,perform,performStmt,eval,written,Bind.bind,Except.bind]
      rfl
    refine ⟨final,?_,?_,frame',rest,scope,?_,?_,memory,initialized,accesses,?_⟩
    · have count : 2*items.length+1+1 = 2*(item::items).length := by
        simp only [List.length_cons]
        omega
      simpa only [count] using (Steps.cons first (Steps.cons second path))
    · have safe' : AccessSafe p a (2*items.length+2)
          {c with todo := .stmt (codeWith (item::items) tail)::c.todo} := by
        simp only [Nat.add_succ,AccessSafe,first,second]
        exact ⟨Or.inl rfl,Or.inl rfl,safe⟩
      simpa only [List.length_cons,Nat.mul_add,Nat.mul_one] using safe'
    · intro i hi
      rcases List.mem_cons.mp hi with rfl | hi
      · rw [kept i.name namesUnique.1]
        exact read_setCell_same (by simpa only [next,frame] using bound)
      · exact assigned i hi
    · intro n hn
      have parts : n ≠ item.name ∧ n ∉ items.map Item.name := by
        simpa only [List.map_cons,List.mem_cons,not_or] using hn
      rw [kept n parts.2]
      exact read_setCell_other (by simpa only [next,frame] using distinct)
        (by simpa only [next,frame] using bound) parts.1

    · exact (localEffect_setCell (by simpa only [frame] using distinct)
        (by simpa only [frame] using bound) (by simp)).trans effect

#print axioms setup_prefix
end SInline.Snapshots

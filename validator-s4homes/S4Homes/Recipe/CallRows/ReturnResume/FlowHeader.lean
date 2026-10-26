import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.ReturnResume.FlowNodes

/-!
[observed] Port of S3 return-resumption control proof over configured executable syntax.
-- @ref LLP 0002.003#118-s4-the-route — retain exact continuation routes after widening homes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
open R3
open Showcase.FragmentV1 FragmentV1Alloc Validator.Lower.FragmentV1.Recipe
open Encode (Item Label)
open Simulation.Frames (lookup_function registerCode)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
def headed (ctx : Context) (path : List Nat) (point : ControlPoint) (exits : Exits)
    (body : Label → Label → Build Unit) : Build Unit := do
  let start ← freshLabel
  let finish ← freshLabel
  mark start
  addNode ctx path point start finish exits
  body start finish

theorem FlowSlice.header {p : Program} {image : Image} {spec : SyntaxImage p image}
    (ctx : Context) (path : List Nat) (point : ControlPoint) (exits : Exits)
    (body : Label → Label → Build Unit) (tail : ∀ start finish, Tail (body start finish))
    (slice : FlowSlice spec (headed ctx path point exits body)) :
    ∃ start finish, ∃ child : FlowSlice spec (body start finish),
      child.start = slice.start ∧ child.finish = slice.finish ∧
      spec.labels[start]? = some slice.start ∧
      (⟨ctx.fn.name, path, point, start, finish, exits.returned, exits.broken, exits.continued⟩ : SymbolicNode) ∈ spec.symbolic.nodes := by
  obtain ⟨start, s1, s1Start, s1End⟩ := slice.freshBind
  obtain ⟨finish, s2, s2Start, s2End⟩ := s1.freshBind
  obtain ⟨marked, s3, markedStart, adjacent, s3End⟩ := s2.split
    (fun _ => tail_bind _ _ (tail_addNode _ _ _ _ _ _) (fun _ => tail start finish))
  obtain ⟨added, child, addedStart, adjacent2, childEnd⟩ := s3.split (fun _ => tail start finish)
  have markFacts := marked.mark start
  have nodeFacts := added.addNode ctx path point start finish exits
  refine ⟨start, finish, child, ?_, childEnd.trans (s3End.trans (s2End.trans s1End)), ?_, nodeFacts.1⟩
  · omega
  · simpa only [markedStart, s2Start, s1Start] using markFacts.1

theorem itemBytes_mod_four (items : List Item) : itemBytes items % 4 = 0 := by
  induction items with
  | nil => rfl
  | cons item items ih =>
    cases item
    all_goals first
      | exact ih
      | (change (4 + itemBytes items) % 4 = 0; omega)

theorem FlowSlice.branch {p : Program} {image : Image} {spec : SyntaxImage p image}
    (label : Label) (target : Nat) (found : spec.labels[label]? = some target)
    (slice : FlowSlice spec (emit (.branch false label))) :
    BranchAt image slice.start target ∧ slice.finish = slice.start + 4 := by
  have outputEq : slice.output = {items := [.branch false label], fresh := slice.fresh} :=
    (congrArg Prod.snd (Except.ok.inj slice.run)).symm
  have whole : spec.symbolic.items = slice.before ++ .branch false label :: slice.after := by
    simpa only [outputEq, List.reverse_cons, List.reverse_nil, List.nil_append, List.append_assoc,
      List.singleton_append] using slice.items
  have relative : relativeLabel spec.labels slice.start label = .ok
      (BitVec.ofInt 64 (Int.ofNat target - Int.ofNat slice.start)) := by
    have lookup : labelOffset spec.labels label = .ok target := by
      change requireSome (spec.labels[label]?) _ = _
      rw [found]
      rfl
    simp only [relativeLabel, lookup, bind, Except.bind, pure, Except.pure]
  have resolved := spec.resolved
  rw [whole, resolveItems_append] at resolved
  cases first : resolveItems spec.labels spec.all slice.before 0 with
  | error e => simp [first, bind, Except.bind] at resolved
  | ok before =>
    have count := resolveItems_length slice.before 0 spec.labels spec.all before first
    have relative' : relativeLabel spec.labels (itemBytes slice.before) label = .ok
        (BitVec.ofInt 64 (Int.ofNat target - Int.ofNat slice.start)) := by
      change relativeLabel spec.labels slice.start label = _
      exact relative
    simp only [first, bind, Except.bind, resolveItems, resolveItem, relative', pure, Except.pure, Nat.zero_add] at resolved
    cases last : resolveItems spec.labels spec.all slice.after (itemBytes slice.before + 4) with
    | error e => simp [last, bind, Except.bind] at resolved
    | ok after =>
      have code : image.intentions = before ++
          .branch false (BitVec.ofInt 64 (Int.ofNat target - Int.ofNat slice.start)) :: after := by
        simpa only [last, bind, Except.bind, pure, Except.pure, Except.ok.injEq] using resolved.symm
      have index : slice.start/4 = before.length := by change itemBytes slice.before / 4 = before.length; omega
      refine ⟨⟨itemBytes_mod_four slice.before, ?_⟩, ?_⟩
      · rw [code, index, List.getElem?_append_right (by omega), Nat.sub_self]
        rfl
      · simp only [FlowSlice.finish, outputEq, List.reverse_cons, List.reverse_nil, List.nil_append, itemBytes]

theorem FlowTarget.label {p : Program} {image : Image} {spec : SyntaxImage p image}
    (fn : Function) (source : ControlContext.Node) (sourceMember : source ∈ ControlContext.function fn)
    (symbolic : SymbolicNode) (member : symbolic ∈ spec.symbolic.nodes)
    (function : symbolic.function = fn.name) (path : symbolic.path = source.path)
    (point : symbolic.source = source.source) (byte : Nat)
    (found : spec.labels[symbolic.startLabel]? = some byte) :
    FlowTarget p image fn (nodeTasks source) byte := by
  obtain ⟨node, nodeMember, nodeFunction, nodePath, nodePoint, start⟩ := image_node_at spec symbolic member byte found
  exact ⟨source, sourceMember, node, nodeMember, nodeFunction.trans function, nodePath.trans path,
    nodePoint.trans point, rfl, start.symm ▸ JumpRoute.refl byte⟩

#print axioms FlowSlice.branch

end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume

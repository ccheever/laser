use exact_plan::*;

// Stack 8 is the first authored stack. No escaping is required.
pub fn plan(len: usize) -> Plan {
    let mut plain = Plan::default();
    let name = StrId(plain.strings.len() as u32);
    plain.strings.push(&"a".repeat(len));
    plain.families.push(FamiliesRow {
        name,
        faces: Default::default(),
    });
    plain.stack_members.push(StackMembersRow {
        kind: StackMemberKind::Family,
        family: Some(FamiliesId(0)),
    });
    plain.stacks.resize(
        8,
        StacksRow {
            members: Default::default(),
        },
    );
    plain.stacks.push(StacksRow {
        members: StackMembersRange { start: 0, len: 1 },
    });
    plain
}

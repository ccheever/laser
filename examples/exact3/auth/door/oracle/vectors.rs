use exact_auth_door::state_name;
use exact_auth_oauth::AccountState::*;

fn main() {
    for (i, state) in [SignedOut, SignedIn, Locked, Unavailable]
        .into_iter()
        .enumerate()
    {
        println!("state\t{i}\t{}", state_name(state));
    }
}

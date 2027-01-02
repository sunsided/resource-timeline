//! Prints what the crate returns natively, as JSON: the cases that `tests/golden.test.js`
//! repeats with the package.
//!
//! A case creates an object and calls its methods, or calls a function. Small random problems
//! with fixed seeds cover every kind of impact, valid and invalid ones.

mod cases;
mod envelopes;
mod plans;
mod random;
mod states;
mod timelines;

use resource_timeline::codec::crc32;
use resource_timeline::share::split;
use resource_timeline::zone::occupy;
use resource_timeline::{Demand, Plan, Timeline};
use serde_json::json;

use cases::{Cases, bytes, demand, result};

/// The functions that are not part of a class.
fn add_functions(cases: &mut Cases) {
    for (pool, margin, needs) in [
        (100, 5, vec![30, 50]),
        (20, 0, vec![0, 15]),
        (11, 1, vec![2, 2, 2]),
        (7, 1, vec![]),
        (10, 1, vec![5, 4]),
        (10, 0, vec![-1]),
    ] {
        let shares = split(pool, margin, &needs).map(|shares| json!(shares.collect::<Vec<_>>()));
        cases.function(
            "splitShares",
            &json!([pool, needs, margin]),
            result(shares, Clone::clone),
        );
    }

    let digits = b"123456789";
    cases.function("crc32", &json!([bytes(digits)]), json!(crc32(digits)));

    let mut plan = Plan::new();
    let zone = plan
        .add_timeline(Timeline::claimable(0, 1, 1).expect("valid"))
        .expect("memory");
    let occupied: Demand = occupy(zone, 2, 9);
    cases.function("occupy", &json!([0, 2, 9]), demand(&occupied));
}

/// Writes all cases to standard output.
fn main() {
    let mut cases = Cases::default();
    add_functions(&mut cases);
    timelines::add(&mut cases);
    states::add(&mut cases);
    plans::add(&mut cases);
    envelopes::add(&mut cases);
    println!("{}", cases.into_json());
}

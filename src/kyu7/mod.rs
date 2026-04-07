pub mod disemvowel;
pub mod is_triangle;

pub fn solve(problem: &str) {
    match problem {
        "is_triangle" => is_triangle::solve(),
        "disemvowel" => disemvowel::solve(),
        _ => eprintln!("Problem not found {problem}."),
    }
}

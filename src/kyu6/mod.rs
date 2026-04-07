mod duplicate_encoder;
mod order;

pub fn solve(problem: &str) {
    match problem {
        "duplicate_encoder" => duplicate_encoder::solve(),
        "order" => order::solve(),
        _ => {}
    }
}

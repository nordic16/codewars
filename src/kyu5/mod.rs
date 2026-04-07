mod is_alphanumeric;
mod subarray_sum;
mod trailing_zeros;

pub fn solve(problem: &str) {
    match problem {
        "subarray_sum" => subarray_sum::solve(),
        "trailing_zeros" => trailing_zeros::solve(),
        "is_alphanumeric" => is_alphanumeric::solve(),
        _ => {}
    }
}

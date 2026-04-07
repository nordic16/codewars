fn trailing_zeros(n: u64) -> u64 {
    let kmax = (n as f32).log(5.0) as u64;
    (1..=kmax).fold(0, |acc, x| acc + n / 5_u64.pow(x as u32))
}

pub fn solve() {
    let n = 32;
    let result = trailing_zeros(n);
    println!("{}", result);
}

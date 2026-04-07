fn is_alphanumeric(password: &str) -> bool {
    !password.is_empty() && password.chars().all(|c| c.is_alphanumeric())
}

pub fn solve() {
    let str = "hello";
    let result = is_alphanumeric(str);
    println!("{}", result);
}

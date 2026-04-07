#[allow(dead_code)]
fn disemvowel(s: &str) -> String {
    s.chars()
        .filter(|c| !"aeiou".contains(c.to_ascii_lowercase()))
        .collect::<String>()
}

#[allow(dead_code)]
pub fn solve() {
    let s = "Hello, World!";
    let result = disemvowel(s);
    println!("{}", result);
}

fn duplicate_encode(word: &str) -> String {
    let word = word.to_lowercase();
    word.chars()
        .map(|c| {
            if word.matches(c).count() == 1 {
                "("
            } else {
                ")"
            }
        })
        .collect::<String>()
}

pub fn solve() {
    let str = "aaasdaskdaksodmaslçkdaskldasknfknsdnkfkskfqwoçir";
    let result = duplicate_encode(str);
    println!("{}", result);
}

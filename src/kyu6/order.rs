fn order(sentence: &str) -> String {
    if sentence.is_empty() {
        return String::from("");
    }

    // code here
    let words = sentence.split(" ").collect::<Vec<&str>>();
    let mut sorted: Vec<(u32, String)> = Vec::with_capacity(words.len());

    words.into_iter().for_each(|wrd| {
        let num = wrd.chars().filter(|ch| ch.is_numeric()).nth(0).unwrap();
        sorted.push((num.to_digit(10).unwrap(), wrd.to_owned()));
    });
    sorted.sort();

    sorted
        .into_iter()
        .map(|(_, wrd)| wrd)
        .collect::<Vec<String>>()
        .join(" ")
}

pub fn solve() {
    let sentence = "is2 Thi1s T4est 3a";
    let result = order(sentence);
    println!("{}", result);
}

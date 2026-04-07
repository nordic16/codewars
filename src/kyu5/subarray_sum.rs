fn max_sequence(seq: &[i32]) -> i32 {
    // avoiding unnecessary calculations.
    if seq.iter().all(|&n| n < 0) || seq.len() == 0 {
        return 0;
    }
    if seq.iter().all(|&n| n > 0) {
        return seq.iter().sum();
    }

    // maximum sum is the sum of the largest elements.
    let mut sums = Vec::<i32>::with_capacity(seq.len());

    // controls nº of elements per sequence...
    (1..=seq.len()).for_each(|i| {
        for j in 0..=seq.len() - i {
            sums.push(seq.iter().skip(j).take(i).sum())
        }
    });

    *sums.iter().max().unwrap()
}

pub fn solve() {
    let seq = vec![
        1, 2, 3, 4, 5, 6, 7, 8, 9, 10, -1, -152, -23, 255, -1, 128, -277,
    ];
    println!("{}", max_sequence(&seq));
}

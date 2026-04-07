#[allow(dead_code)]
fn is_triangle(a: u32, b: u32, c: u32) -> bool {
    a + b > c && a + c > b && b + c > a
}

#[allow(dead_code)]
pub fn solve() {
    let a = 3;
    let b = 4;
    let c = 5;
    println!("{}", is_triangle(a, b, c));
}

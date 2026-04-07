mod kyu1;
mod kyu2;
mod kyu3;
mod kyu4;
mod kyu5;
mod kyu6;
mod kyu7;

fn main() {
    let mut args = std::env::args();
    if args.len() < 3 {
        println!("Usage: codewars [kyu[1-7]] [problem_name]");
        std::process::exit(1);
    }
    let kyu = args.nth(1).unwrap(); // consumes previous values...
    let problem = args.nth(0).unwrap();

    match kyu.as_str() {
        "kyu1" => {}
        "kyu2" => {}
        "kyu3" => {}
        "kyu4" => {}
        "kyu5" => kyu5::solve(&problem),
        "kyu6" => kyu6::solve(&problem),
        "kyu7" => kyu7::solve(&problem),
        _ => {
            println!("Invalid kyu level");
            std::process::exit(1);
        }
    }
}

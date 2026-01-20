const FIZZ: &'static str = "Fizz";
const BUZZ: &'static str = "Buzz";

fn main() {
    for num in 1..=30 {
        if is_fizz(&num) && is_buzz(&num) {
            println!("{FIZZ}{BUZZ}: {num}");
        } else if is_fizz(&num) {
            println!("{FIZZ}: {num}");
        } else if is_buzz(&num) {
            println!("{BUZZ}: {num}");
        }
    }
}

fn is_fizz<'a>(num: &'a i32) -> bool {
    *num % 3 == 0
}

fn is_buzz<'a>(num: &'a i32) -> bool {
    *num % 5 == 0
}

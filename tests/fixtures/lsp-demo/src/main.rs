/// Add two numbers.
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let total = add(1, 2);
    let unused = 3;
    println!("{total}");
}

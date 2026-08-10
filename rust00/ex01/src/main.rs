fn ft_countdown(n: u32) {
    let mut decrement = n;

    while decrement > 0 {
        print!("{} ", decrement);
        decrement = decrement - 1;
    }
    println!("{}", decrement);
}

// fn main() {
//     ft_countdown(42);
// }

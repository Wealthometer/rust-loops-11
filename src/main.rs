fn main() {
    // creating a loop that prints 5x
    let mut count = 0;
    loop { 
        count += 1;

        println!("Hello, world! {}", count);

        if count == 5 {
            break;
        }
    }
    println!("The great Loop has ended.!!!");
}

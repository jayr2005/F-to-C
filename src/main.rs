use std::io;

fn main() {
    println!("Enter the temperature in fahrenheit!");

    let mut x = String::new();

    io::stdin()
        .read_line(&mut x)
        .expect("Failed to read line");

    let x: f64 = x.trim().parse().expect("Please type a number!");

    let c_temp: f64 = far_to_cel(x);

    println!("The temperature in Celcius is: {c_temp}");
}
fn far_to_cel(x: f64) -> f64 {
    (x - 32.0) / 1.8
}
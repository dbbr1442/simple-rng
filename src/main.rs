use simple_rng::{GetRandomNumber, GetRandomRange, Rng};

fn main() {
    let mut rng = Rng::new(simple_rng::Mode::Random).unwrap();

    println!("Unbounded random numbers:");
    for _ in 0..50 {
        let num: i32 = rng.random_nuber().unwrap();
        println!("{}", num);
    }

    println!("\nBounded random numbers (10-20):");
    for _ in 0..50 {
        let num: i32 = rng.random_range(10..=20).unwrap();
        println!("{}", num);
    }
}

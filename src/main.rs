use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Guess the number!");

    let secret_number = rand::rng().random_range(1..=10);
    println!("神秘數字是：{secret_number}");
    loop {
        println!("Please input your guess.");

        let mut num = String::new();
        io::stdin().read_line(&mut num).expect("讀取發生錯誤。");

        let guess: u32 = num.trim().parse().expect("數字轉換發生錯誤！");
        println!("The number you guess is: {num}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("{guess} : 太小！"),
            Ordering::Greater => println!("{guess} : 太大！"),
            Ordering::Equal => {
                println!("{guess} : 成功！");
                break;
            }
        }
    }
}

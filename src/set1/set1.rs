use super::*;

pub fn solve() {
    println!("--Set 1--");
    let sols = [ch1::solve, ch2::solve, ch3::solve, ch4::solve, ch5::solve, ch6::solve, ch7::solve, ch8::solve];

    for (i, sol) in sols.iter().enumerate() {
        println!("");
        println!("--Ch {}--", i+1);
        sol();
    }
}

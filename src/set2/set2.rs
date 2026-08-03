use super::*;

pub fn solve() {
    println!("--Set 2--");
    let sols = [ch1::solve, ch2::solve, ch3::solve];

    for (i, sol) in sols.iter().enumerate() {
        if i > 0 {
            println!("");
        }
        println!("--Ch {}--", i+1);
        sol();
    }
}

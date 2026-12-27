//! Looks serial numbers up in the app's table: `cargo run -p openpianotuner-app --example years -- "Yamaha U1" "J 12 345 678"`.
//! With no maker it reads lines of maker, tab and number, so that many can be tried at once.

use openpianotuner_app::years::{Answer, look_up};

fn show(make: &str, serial: &str) {
    match look_up(make, serial) {
        Answer::Built(all) => {
            for b in all {
                println!("{make}\t{serial}\t{}\t{}\t{}\t{}\tsources {}\tpianos {}", b.kind, b.year, b.from, b.to, b.sources, b.pianos);
            }
        }
        other => println!("{make}\t{serial}\t{other:?}"),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let [make, serial] = &args[..] {
        return show(make, serial);
    }
    for line in std::io::stdin().lines().map_while(Result::ok) {
        if let Some((make, serial)) = line.split_once('\t') {
            show(make, serial);
        }
    }
}

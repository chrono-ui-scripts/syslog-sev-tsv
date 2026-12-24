use std::env;
use std::io::{self, BufRead};

fn main() {
    let min_sev: u8 = env::var("MIN_SEV").ok().and_then(|v| v.parse().ok()).unwrap_or(4);
    let mut rows: Vec<(u8, String)> = io::stdin().lock().lines().flatten().filter_map(|l| {
        let (s, msg) = l.split_once(' ')?;
        let sev: u8 = s.parse().ok()?;
        (sev <= min_sev).then(|| (sev, msg.to_string()))
    }).collect();
    rows.sort();
    for (s, m) in rows { println!("{s}\t{m}"); }
}
#[allow(dead_code)]
fn is_flag(s: &str) -> bool { s.starts_with('-') }

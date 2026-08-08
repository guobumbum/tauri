fn main() {
    let now = chrono::Utc::now();
    let s = now.to_rfc3339();
    println!("to_rfc3339: {s}");
    let s2 = now.to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    println!("to_rfc3339_opts(Secs): {s2}");
}

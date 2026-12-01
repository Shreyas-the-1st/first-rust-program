
fn main() {
    println!("Rust in Bioinformatics");

    let sequence: &str = "ATGATTCCTCATGAAGAGCCTGGATCCCCTACAGAAATCAAATGTGACTTTCCGTTTATCAGACTAAAATCAGAGCCATCCAGACAGTGA";

    let length: f64 = sequence.len();

    println!("DNA Sequence: {}", sequence);
    println!("Sequence Length: {} bp", length);
}

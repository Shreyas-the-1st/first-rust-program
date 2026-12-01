
fn main() {
    println!("Rust in Bioinformatics");

    let sequence: &str = "ATGATTCCTCATGAAGAGCCTGGATCCCCTACAGAAATCAAATGTGACTTTCCGTTTATCAGACTAAAATCAGAGCCATCCAGACAGTGA";

    let length: usize = sequence.len();

    println!("DNA Sequence: {}", sequence);
    println!("Sequence Length: {} bp", length);
}

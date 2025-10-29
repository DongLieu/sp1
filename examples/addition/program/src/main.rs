#![no_main]
sp1_zkvm::entrypoint!(main);

pub fn main() {
    let a = sp1_zkvm::io::read::<u32>();
    let b = sp1_zkvm::io::read::<u32>();

    let sum = a + b;

    // Emit the sum so the script can read it from the public values.
    sp1_zkvm::io::commit(&sum);
}

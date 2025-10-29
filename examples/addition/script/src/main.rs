use std::convert::TryInto;

use sp1_sdk::{include_elf, utils, ProverClient, SP1Stdin};

const ADDITION_ELF: &[u8] = include_elf!("addition-program");

fn main() {
    utils::setup_logger();

    // Configure the program input.
    let a = 7u32;
    let b = 5u32;

    let mut stdin = SP1Stdin::new();
    stdin.write(&a);
    stdin.write(&b);

    let client = ProverClient::from_env();

    // Generate proving & verifying keys for the addition program.
    let (pk, vk) = client.setup(ADDITION_ELF);

    // Produce a compressed proof.
    let proof = client.prove(&pk, &stdin).compressed().run().unwrap();

    // Verify immediately as a sanity check.
    client.verify(&proof, &vk).unwrap();

    println!("Generated proof for {a} + {b}");
    println!("public values: {:?}", proof.public_values.to_vec());
    // Optional: read the sum that the program wrote to the public values stream.
    let public_values = proof.public_values.to_vec();
    if let Some(sum_bytes) = public_values.chunks_exact(4).next() {
        let sum = u32::from_le_bytes(sum_bytes.try_into().unwrap());
        println!("sum from public values: {sum}");
    }
}

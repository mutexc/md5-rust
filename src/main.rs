#![allow(warnings)]
use std::env::args;
use std::fs::{self, File};
use std::io::{self, BufReader, prelude::*};
use std::path::absolute;

const READER_SIZE: usize = 4096;

// initial split input data into 512 bit chunks (64 bytes)
fn split_to_512(input: &[u8]) -> Vec<&[u8]> {
    input.chunks(64).collect()
}
// chunks padding
fn pad(message: &mut Vec<u8>) {
    let message_len_bits = (message.len() as u64) * 8;
    message.push(0x80);

    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&message_len_bits.to_le_bytes());
}
// shift constants
fn shift_constants() -> [u32; 64] {
    [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5,
        9, 14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10,
        15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
    ]
}
// additive constants
fn additive_constants() -> [u32; 64] {
    let mut k: [u32; 64] = [0; 64];
    for i in 0..64 {
        let sin_val = ((i + 1) as f64).sin().abs();
        let scaled = 2.0_f64.powi(32) * sin_val;
        k[i] = scaled.floor() as u32;
    }
    k
}

fn main() {
    let mut a0: u32 = 0x67452301;
    let mut b0: u32 = 0xefcdab89;
    let mut c0: u32 = 0x98badcfe;
    let mut d0: u32 = 0x10325476;

    let mut args = args();
    if args.len() < 2 {
        println!("[x] Usage: md5-rust [FILE]");
        std::process::exit(2);
    }
    // buffer to ultimately read into
    let mut buffer: [u8; 4096] = [0; 4096];

    let filename = args.nth(1).unwrap();
    let file_h = File::open(filename).unwrap();
    let mut buf_reader = BufReader::new(file_h);
    let mut file_data = Vec::new();
    buf_reader.read_to_end(&mut file_data).unwrap();

    pad(&mut file_data);
    let mut chunks = split_to_512(&file_data);

    let K = additive_constants();
    let s = shift_constants();
    // Do the operations
    for chunk in chunks {
        let mut A = a0;
        let mut B = b0;
        let mut C = c0;
        let mut D = d0;
        for i in 0..64 {
            let mut F: u32 = 0;
            let mut g: u32 = 0;
            if i >= 0 && i <= 15 {
                F = (B & C) | ((!B) & D);
                g = i;
            } else if i >= 16 && i <= 31 {
                F = (D & B) | ((!D) & C);
                g = (5 * i + 1) % 16;
            } else if i >= 32 && i <= 47 {
                F = B ^ C ^ D;
                g = (3 * i + 5) % 16;
            } else if i >= 48 && i <= 63 {
                F = C ^ (B | (!D));
                g = (7 * i) % 16;
            }
            let word_index = g as usize * 4;
            let word = u32::from_le_bytes(chunk[word_index..word_index + 4].try_into().unwrap());

            F = F
                .wrapping_add(A)
                .wrapping_add(K[i as usize])
                .wrapping_add(word as u32);
            A = D;
            D = C;
            C = B;
            B = B.wrapping_add(u32::rotate_left(F, s[i as usize]));
        }
        a0 = a0.wrapping_add(A);
        b0 = b0.wrapping_add(B);
        c0 = c0.wrapping_add(C);
        d0 = d0.wrapping_add(D);
    }
    let digest = [
        a0.to_le_bytes(),
        b0.to_le_bytes(),
        c0.to_le_bytes(),
        d0.to_le_bytes(),
    ]
    .concat();
    for byte in digest {
        print!("{:02x}", byte);
    }
    println!();
}

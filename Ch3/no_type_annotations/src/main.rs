fn main() {
    let guess: u32 = "42".parse().expect("Not a number!");
    println!("The result is: {guess}");

    // Integer types
    // i8: signed 8-bit, 
    // u8: unsigned 8-bit
    // i16: signed 16-bit, 
    // u16: unsigned 16-bit
    // i32: signed 32-bit, 
    // u32: unsigned 32-bit (default)
    // i64: signed 64-bit, 
    // u64: unsigned 64-bit
    // i128: signed 128-bit, 
    // u128: unsigned 128-bit
    // isize: signed architecture dependent, 
    // usize: unsigned architecture dependent

    // Integer Literals
    // Decimal: 98_222 - 98222 basically
    // Hex: 0xff
    // Octal: 0o77
    // Binary: 0b1111_0000
    // Byte (u8 only): b'A'

    // Floating-Point Types
    // f32: 32 bit
    // f64: 64-bit (default)
    
    let x = 2.0; // f64
    println!("{x}");
    let y: f32 = 3.0; //f32
    println!("{y}");

    let sum = 5 + 10; // Result: 15
    println!("{sum}");
    let difference = 95.5 - 4.3; // Result: 91.2
    println!("{difference}");
    let product = 4 * 30; // Result: 120
    println!("{product}");
    let quotient = 56.7 / 32.2; // Result: 1.7608695652173911
    println!("{quotient}");
    let truncated = -5 / 3; // Results in -1
    println!("{truncated}");
    let remainder = 43 % 5; // Result: 3
    println!("{remainder}");

    // Boolean Types
    // true and false
    let t = true;
    let f: bool = false; // with explicit type annotation
    println!("{t} and {f}");

    // Character Types
    // char
    let c = 'z';
    let z: char = 'Z'; // with explicit type annotation
    let heart_eyed_cat = '😻';
    println!("{c} {z} {heart_eyed_cat}");
}

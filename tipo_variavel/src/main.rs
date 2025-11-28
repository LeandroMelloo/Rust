fn main() {
    let variavel: i8 = 126;  // i8 -> inteiro de 8 bits, pode armazenar valores de -128 a 127
    println!("variavel = {}", variavel);

    let variavel: i16 = 32000; // i16 -> inteiro de 16 bits, pode armazenar valores de -32.768 a 32.767
    println!("variavel = {}", variavel);

    let variavel: i32 = 2000000; // i32 -> inteiro de 32 bits, pode armazenar valores de -2.147.483.648 a 2.147.483.647
    println!("variavel = {}", variavel);

    let variavel: i64 = 9000000000; // i64 -> inteiro de 64 bits, pode armazenar valores de -9.223.372.036.854.775.808 a 9.223.372.036.854.775.807
    println!("variavel = {}", variavel);

    let variavel: u8 = 250; // u8 -> inteiro sem sinal de 8 bits, pode armazenar valores de 0 a 255
    println!("variavel = {}", variavel);

    let variavel: u16 = 60000; // u16 -> inteiro sem sinal de 16 bits, pode armazenar valores de 0 a 65.535
    println!("variavel = {}", variavel);

    let variavel: u32 = 4000000000; // u32 -> inteiro sem sinal de 32 bits, pode armazenar valores de 0 a 4.294.967.295
    println!("variavel = {}", variavel);

    let variavel: u64 = 18000000000000000000; // u64 -> inteiro sem sinal de 64 bits, pode armazenar valores de 0 a 18.446.744.073.709.551.615
    println!("variavel = {}", variavel);

    let variavel: f32 = 3.14; // f32 -> ponto flutuante de 32 bits
    println!("variavel = {}", variavel);

    let variavel: f64 = 2.718281828459045; // f64 -> ponto flutuante de 64 bits
    println!("variavel = {}", variavel);

    let variavel: bool = true; // bool -> booleano, pode ser true ou false
    println!("variavel = {}", variavel);

    let variavel: char = 'R'; // char -> caractere Unicode de 4 bytes
    println!("variavel = {}", variavel);

    let variavel = 300; // inferência de tipo, o compilador deduz que é i32
    println!("variavel = {}, tamanho = {} bytes", variavel, std::mem::size_of_val(&variavel));
}

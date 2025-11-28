const SECONDS_IN_A_MINUTE: u32 = 60; // constante para segundos em um minuto, CONSTANTE é imutável e deve ser em maiúsculas

fn main() { // ponto de entrada do programa
    let _total = 30; // variável imutável, _ indica que não será usada
    let total = 30; // variável mutável

    const MINUTES_IN_AN_HOUR: u32 = 60; // constante para minutos em uma hora
    const SECONDS_IN_AN_HOUR: u32 = SECONDS_IN_A_MINUTE * MINUTES_IN_AN_HOUR; // constante para segundos em uma hora

    { // início de um novo bloco interno
        let total = total + 35; // shadowing, cria uma nova variável total
        println!("Trabalhou {} horas", total); // imprime o valor de total
    } // final do bloco interno

    let total_em_segundos = total * SECONDS_IN_AN_HOUR; // calcula total em segundos
    println!("Trabalhou {} segundos", total_em_segundos); // imprime o valor de

    println!("Trabalhou {} horas", total); // imprime o valor de total
} // final do bloco main
// drop do programa


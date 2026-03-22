// Existe apenas um loop simples no código
// Nessa função n influência porque ele determina quantas vezes o loop vai iterar, quanto maior for o número em n, mais vezes o loop será executado
// Complexidade: O(log n) 

pub fn potencias_de_dois(n: u64) {
    let mut i: u64 = 1;
    while i < n {
        println!("{}", i);
        i *= 2;
    }
}

fn main() {
    potencias_de_dois(20);
}

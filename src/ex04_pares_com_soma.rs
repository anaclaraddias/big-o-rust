// Existem 2 loops aninhados no código
// Nessa função n influência porque ele será percorrido complemetamente 1 vez e a cada iteração ainda será parcialmente percorrido novamente
// Complexidade: O(n²) 

pub fn pares_com_soma(lista: &[i32], alvo: i32) {
    for i in 0..lista.len() {
        for j in (i + 1)..lista.len() {
            if lista[i] + lista[j] == alvo {
                println!("{} {}", lista[i], lista[j]);
            }
        }
    }
}

fn main() {
    let lista: &[i32] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
    pares_com_soma(lista, 10);
}

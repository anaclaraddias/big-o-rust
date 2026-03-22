// Existe recursividade no código e um loop simples
// A função divide recursivamente a lista em duas metades e depois realiza o merge das duas partes. Como existem ‘log n’ níveis de divisão e cada nível percorre n elementos, a complexidade total é O(n log n)
// O(n log n)

pub fn merge_sort(lista: Vec<i32>) -> Vec<i32> {
    if lista.len() <= 1 {
        return lista; // caso base — devolve a posse
    }

    let meio = lista.len() / 2;
    let esquerda = merge_sort(lista[..meio].to_vec()); // nova alocação
    let direita = merge_sort(lista[meio..].to_vec()); // nova alocação

    merge(esquerda, direita)
}

fn merge(esquerda: Vec<i32>, direita: Vec<i32>) -> Vec<i32> {
    let mut resultado = Vec::new();
    let mut i = 0;
    let mut j = 0;

    while i < esquerda.len() && j < direita.len() {
        if esquerda[i] <= direita[j] {
            resultado.push(esquerda[i]);
            i += 1;
        } else {
            resultado.push(direita[j]);
            j += 1;
        }
    }

    resultado.extend_from_slice(&esquerda[i..]);
    resultado.extend_from_slice(&direita[j..]);

    resultado
}

fn main() {
    let lista = vec![38, 27, 43, 3, 9, 82, 10];
    let resultado = merge_sort(lista);
    println!("Resultado: {:?}", resultado);
}

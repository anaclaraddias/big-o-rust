// Existe apenas 1 loop simples no código
// Nessa função n influência porque todas as vezes que o loop é executado, a lista cai pela metade
// Complexidade: O(log n)

pub fn busca_binaria(lista: &[i32], alvo: i32) -> Option<usize> {
    let mut esquerda: isize = 0;
    let mut direita: isize = lista.len() as isize - 1;

    while esquerda <= direita {
        let meio = (esquerda + direita) / 2;
        let idx = meio as usize;

        if lista[idx] == alvo {
            return Some(idx);
        } else if lista[idx] < alvo {
            esquerda = meio + 1;
        } else {
            direita = meio - 1;
        }
    }

    None
}

fn main() {
    let lista: &[i32] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
    let resultado = busca_binaria(lista, 5);
    println!("Resultado: {:?}", resultado);
}

#[test]
fn teste_deve_retornar_indice_meio() {
    let lista: &[i32] = &[1, 2, 3, 4, 5];
    let resultado = busca_binaria(lista, 3);

    assert!(resultado == Some(2));  
}

#[test]
fn teste_deve_retornar_indice_inicio() {
    let lista: &[i32] = &[1, 2, 3, 4, 5];
    let resultado = busca_binaria(lista, 1);

    assert!(resultado == Some(0));  
}

#[test]
fn teste_deve_retornar_indice_final() {
    let lista: &[i32] = &[1, 2, 3, 4, 5];
    let resultado = busca_binaria(lista, 5);

    assert!(resultado == Some(4));  
}

// Existe apenas 1 loop simples no código
// Nessa função n influência no tempo de execução porque a lista de entrada é percorrida completamente
// Complexidade: O(n)

pub fn somar_lista(lista: &[i32]) -> i32 {
    let mut total = 0;

    for &elemento in lista {
        total += elemento;
    }

    total
}

fn main() {
    let lista: &[i32] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    let resultado = somar_lista(lista);
    println!("Resultado: {:?}", resultado);
}

#[test]
fn teste_deve_retornar_total() {
    let lista: &[i32] = &[1, 2, 3, 4, 5];
    let resultado = somar_lista(lista);

    assert!(resultado == 15);  
}

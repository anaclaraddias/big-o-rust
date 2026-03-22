// Não existem loops no código, apenas recursão
// Nessa função n influência porque ele determina quantas vezes a recursão será executada, a cada execução duas novas chamadas recursivas são geradas
// Complexidade: O(2n)

pub fn fibonacci_recursivo(n: u64) -> u64 {
    if n <= 1 {
        return n; // caso base — âncora da recursão
    }

    fibonacci_recursivo(n - 1) + fibonacci_recursivo(n - 2)
}

fn main() {
    let resultado = fibonacci_recursivo(20);
    println!("Resultado: {:?}", resultado);
}

#[test]
fn teste_deve_retornar_fibonacci() {
    let resultado = fibonacci_recursivo(15);

    assert!(resultado == 610);  
}
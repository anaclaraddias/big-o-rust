// Existem 3 loops no código, 1 simples e 2 aninhados
// Nessa função n influência porque ele será percorrido complemetamente 1 vez, depois percorrido novamente e a cada iteração percorrido novamente
// Complexidade: O(n²) 

pub fn imprimir_pares_e_pares(lista: &[i32]) {
    for &x in lista {
        println!("{}", x);
    }

    for &x in lista {
        for &y in lista {
            println!("({}, {})", x, y);
        }
    }
}

fn main() {
    let lista: &[i32] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
    imprimir_pares_e_pares(lista);
}

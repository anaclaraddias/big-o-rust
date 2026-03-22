// Nenhum loop existe na função
// Nessa função o tamanho de n não influência em nada em sua execução, já que a lista não é percorrida
// Complexidade: O(1)

pub fn verificar_primeiro(lista: &[i32]) -> Option<i32> {
    if lista.is_empty() {
        None
    } else {
        Some(lista[0])
    }
}

fn main() {
    let lista: &[i32] = &[10, 20, 30];
    let resultado = verificar_primeiro(lista);
    println!("Resultado: {:?}", resultado);
}

#[test]
fn teste_deve_retornar_vazio() {
    let lista: &[i32] = &[];
    let resultado = verificar_primeiro(lista);

    assert!(resultado == None);  
}

#[test]
fn teste_deve_retornar_elemento() {
    let lista: &[i32] = &[6, 19, 20];
    let resultado = verificar_primeiro(lista);

    assert!(resultado == Some(6));  
}

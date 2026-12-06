use crate::models::cliente::Cliente;

pub fn get_clientes() -> Vec<Cliente> {
    vec![
        Cliente { id: 1, nome: "Rose".to_string(), cpf: "12321435".to_string() },
        Cliente { id: 2, nome: "Arthur".to_string(), cpf: "23451234".to_string()},
        Cliente { id: 3, nome: "Andre".to_string(), cpf: "321453278".to_string()},
    ]
}

pub fn criar_cliente(nome:String, cpf:String) -> bool {
     // salvar os dados no banco de dados
    println!("Nome do Cliente {}", nome);
    println!("Cpf do Cliente {}", cpf);

    true
}

pub fn alterar(id: u32, nome:String, cpf:String) -> bool {
     // salvar os dados no banco de dados
    println!("Id do Cliente {}", id);
    println!("Nome do Cliente {}", nome);
    println!("Cpf do Cliente {}", cpf);

    true
}

pub fn excluir_por_id(id: u32) -> bool {
     // simula a exclusão de dados
    println!("Id do Cliente {}", id);

    false
}

pub fn get_cliente_by_id(_id: u32) -> Cliente {
     //Simulando de retornando um dado no banco de dados de cliente
    println!("ID: {}", _id);
    Cliente  { id: _id, nome: "Cliente 1".to_string(), cpf: "000.000.000-01".to_string() }
}



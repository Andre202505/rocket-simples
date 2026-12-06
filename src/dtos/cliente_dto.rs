#[derive(FromForm)]
pub struct ClienteDto {
   pub id: u32,
   pub nome: String,
   pub cpf: String,
}
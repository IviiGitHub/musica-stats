pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

pub mod dominio;
pub mod filtro;
pub mod importadores;
pub mod ranking;
pub mod repositorio;
pub mod schema;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}

#[derive(Debug)]
pub struct CustomError(pub String);

impl std::fmt::Display for CustomError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(formatter, "{}", self.0)
    }
}

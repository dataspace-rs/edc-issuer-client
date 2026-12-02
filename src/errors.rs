pub type Result<T> = std::result::Result<T, IdentityIssuerError>;

#[derive(Debug)]
pub enum IdentityIssuerError {
  Reqwest(reqwest::Error),
  Response(Box<reqwest::Response>),
}

impl From<reqwest::Error> for IdentityIssuerError {
  fn from(err: reqwest::Error) -> Self {
    Self::Reqwest(err)
  }
}

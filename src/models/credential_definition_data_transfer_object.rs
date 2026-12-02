use serde::Serialize;

#[derive(Serialize, Debug, Clone)]
pub struct CredentialDefinitionDataTransferObject {
  #[serde(skip_serializing_if = "Option::is_none", default)]
  pub id: Option<String>,
  pub credential_type: String,
  #[serde(skip_serializing_if = "Option::is_none", default)]
  pub format: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none", default)]
  pub json_schema: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none", default)]
  pub json_schema_url: Option<String>,
  pub validity: i64,
  #[serde(skip_serializing_if = "Vec::is_empty", default)]
  pub attestations: Vec<String>,
  #[serde(skip_serializing_if = "Vec::is_empty", default)]
  pub rules: Vec<serde_json::Value>,
  #[serde(skip_serializing_if = "Vec::is_empty", default)]
  pub mappings: Vec<serde_json::Value>,
}

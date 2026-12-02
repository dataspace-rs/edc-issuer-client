use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CredentialDefinition {
  pub id: String,
  pub credential_type: String,
  pub format: String,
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

  pub participant_context_id: String,
  #[serde(skip_serializing_if = "Vec::is_empty", default)]
  pub additional_context: Vec<String>,
}

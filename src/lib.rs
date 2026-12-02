mod errors;
pub mod models;

pub use errors::*;
use models::*;
use serde::Serialize;
use std::fmt::Display;

static CREDENTIALS_DEFINITIONS: &str = "credentialdefinitions";

#[derive(Debug, Clone, PartialEq)]
pub enum IssuerClientVersion {
  V1Alpha,
  V1Beta,
  V1,
}

impl Display for IssuerClientVersion {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
      IssuerClientVersion::V1Alpha => write!(f, "v1alpha"),
      IssuerClientVersion::V1Beta => write!(f, "v1beta"),
      IssuerClientVersion::V1 => write!(f, "v1"),
    }
  }
}

pub struct IssuerClient {
  client: reqwest::Client,
  endpoint: String,
  bearer_token: Option<String>,
  api_key: Option<String>,
  version: IssuerClientVersion,
}

impl IssuerClient {
  pub fn new(
    client: reqwest::Client,
    endpoint: String,
    bearer_token: Option<String>,
    api_key: Option<String>,
    version: IssuerClientVersion,
  ) -> Self {
    Self {
      client,
      endpoint,
      bearer_token,
      api_key,
      version,
    }
  }

  pub async fn create_credential_definition(
    &self,
    participant_context_id: &str,
    credential_definition_data_transfer_object: &CredentialDefinitionDataTransferObject,
  ) -> Result<()> {
    let url = self.resources_url(participant_context_id, CREDENTIALS_DEFINITIONS);
    let request_builder = self.authorize(self.client.post(&url));

    let response = request_builder
      .json(credential_definition_data_transfer_object)
      .send()
      .await?;

    if response.status().is_success() {
      Ok(())
    } else {
      Err(IdentityIssuerError::Response(Box::new(response)))
    }
  }

  pub async fn update_credential_definition(
    &self,
    participant_context_id: &str,
    credential_definition_data_transfer_object: &CredentialDefinitionDataTransferObject,
  ) -> Result<()> {
    let url = self.resources_url(participant_context_id, CREDENTIALS_DEFINITIONS);
    let request_builder = self.authorize(self.client.put(&url));

    let response = request_builder
      .json(credential_definition_data_transfer_object)
      .send()
      .await?;

    if response.status().is_success() {
      Ok(())
    } else {
      Err(IdentityIssuerError::Response(Box::new(response)))
    }
  }

  pub async fn get_credential_definition_by_id(
    &self,
    participant_context_id: &str,
    credential_definition_id: &str,
  ) -> Result<CredentialDefinition> {
    let url = self.resource_url(
      participant_context_id,
      CREDENTIALS_DEFINITIONS,
      credential_definition_id,
    );
    let request_builder = self.authorize(self.client.get(&url));

    let response = request_builder.send().await?;

    if response.status().is_success() {
      Ok(response.json().await?)
    } else {
      Err(IdentityIssuerError::Response(Box::new(response)))
    }
  }

  pub async fn query_credential_definitions(
    &self,
    participant_context_id: &str,
  ) -> Result<Vec<CredentialDefinition>> {
    let url = self.resource_url(participant_context_id, CREDENTIALS_DEFINITIONS, "query");
    let request_builder = self.authorize(self.client.post(&url));

    #[derive(Serialize)]
    struct QuerySpec {}
    let query = QuerySpec {};

    let response = request_builder.json(&query).send().await?;

    if response.status().is_success() {
      Ok(response.json().await?)
    } else {
      Err(IdentityIssuerError::Response(Box::new(response)))
    }
  }

  pub async fn delete_credential_definition_by_id(
    &self,
    participant_context_id: &str,
    credential_definition_id: &str,
  ) -> Result<()> {
    let url = self.resource_url(
      participant_context_id,
      CREDENTIALS_DEFINITIONS,
      credential_definition_id,
    );
    let request_builder = self.authorize(self.client.delete(&url));

    let response = request_builder.send().await?;

    if response.status().is_success() {
      Ok(())
    } else {
      Err(IdentityIssuerError::Response(Box::new(response)))
    }
  }

  /// Base URL for a given participant-scoped resource collection, e.g.
  /// `{endpoint}/{version}/participants/{id}/holders`.
  fn resources_url(&self, participant_context_id: &str, resource: &str) -> String {
    format!(
      "{}/{}/participants/{participant_context_id}/{resource}",
      self.endpoint, self.version
    )
  }

  /// Base URL for a given participant-scoped resource collection, e.g.
  /// `{endpoint}/{version}/participants/{id}/holders`.
  fn resource_url(
    &self,
    participant_context_id: &str,
    resource: &str,
    resource_id: &str,
  ) -> String {
    self.resources_url(participant_context_id, &format!("{resource}/{resource_id}"))
  }

  fn authorize(&self, request_builder: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
    let request_builder = if let Some(bearer_token) = &self.bearer_token {
      request_builder.header("Authorization", format!("Bearer {bearer_token}"))
    } else {
      request_builder
    };

    if let Some(api_key) = &self.api_key {
      request_builder.header("x-api-key", api_key)
    } else {
      request_builder
    }
  }
}

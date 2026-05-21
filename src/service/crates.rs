use std::{collections::HashMap, sync::Arc};

use serde::Deserialize;
use tokio::{
    sync::{RwLock, mpsc::Sender},
    task::JoinHandle,
};
use tracing::{debug, error};

use crate::app::AppEvent;

/// `CrateFetchedData` represents the data structure used for transfering
/// response from crates.io APIs `crate_response` along some useful metadata like
/// `reqeusted_dep_name` and `requested_dep_version` used while fetching the data
#[derive(Debug, Clone)]
pub struct CrateFetchedData {
    pub crate_response: CrateResponse,
    pub requested_dep_name: String,
    pub requested_dep_version: String,
}

impl CrateFetchedData {
    pub fn new(
        crate_response: CrateResponse,
        requested_dep_name: String,
        requested_dep_version: String,
    ) -> Self {
        Self {
            crate_response,
            requested_dep_name,
            requested_dep_version,
        }
    }
}

/// CrateResponse represents deserialized root of JSON data
/// returned from the crates.io API
/// it contains just part of all the data available
#[derive(Debug, Deserialize, Clone)]
pub struct CrateResponse {
    #[serde(rename = "crate")]
    pub krate: CrateInfo,
    pub versions: Vec<CrateVersionMetadata>,
}

/// CrateInfo represents deserialized JSON data about the crate module/package
#[derive(Debug, Deserialize, Clone)]
pub struct CrateInfo {
    pub id: String,
    pub name: String,
    pub keywords: Vec<String>,
    pub categories: Vec<String>,
    pub max_stable_version: String,
    pub description: Option<String>,
    pub homepage: Option<String>,
    pub documentation: Option<String>,
    pub repository: Option<String>,
}

/// CrateVersionMetadata represents deserialized JSON data about all versions of package available
#[derive(Debug, Deserialize, Clone)]
pub struct CrateVersionMetadata {
    pub id: u32,
    pub num: String,
}

/// CratesError is enum representing the custom error states
/// that can occur while communicating with crates.io APIs
#[derive(Debug, Clone)]
pub enum CratesError {
    Http(String),
    Json(String),
    Channel(String),
}

/// Crates is the data structure base for our service responsible for
/// data exchange with crates.io APIs
#[derive(Debug, Clone)]
pub struct Crates {
    sender: Sender<AppEvent>,
    base_url: String,
    cache: Arc<RwLock<HashMap<(String, String), CrateFetchedData>>>,
}

impl Crates {
    /// Crates::new creates instance of `Crates` service that can be used to communicate
    /// with crates.io APIs
    /// provided `sender` is used for async communication with the service as the interaction
    /// with APIs happen in other thread
    pub fn new(sender: Sender<AppEvent>) -> Self {
        Self {
            sender,
            base_url: String::from("https://crates.io/api/v1/crates"),
            cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// creates instance of the `Crates` service mainly for the purpose of testing
    /// with a provided `base_url`
    pub fn with_base_url(sender: Sender<AppEvent>, base_url: String) -> Self {
        Self {
            sender,
            base_url,
            cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// fetches the dependency from crates.io APIs based on provided `dep_name` and `dep_version`
    /// this method is implemented as fire-and-forget
    /// any response either success or failure/error is propagated though channel communication
    pub fn fetch_dependency(&self, dep_name: &str, dep_version: &str) -> JoinHandle<()> {
        let sender = self.sender.clone();
        let url = format!("{}/{}", self.base_url, dep_name);
        let dep_name = dep_name.to_string();
        let dep_version = dep_version.to_string();
        let cache = self.cache.clone();

        let join_handle = tokio::spawn(async move {
            // first check the cache
            let cache_key = (dep_name.clone(), dep_version.clone());
            // read lock to the cache, it will wait just in case there is write lock present
            // at this time
            let cached_value = {
                // acquire the read lock gueard in this small scope to limit the time reserved
                // to keep the lock closed for others
                let read_lock_guard = cache.read().await;
                read_lock_guard.get(&cache_key).cloned()
            };
            if let Some(data) = cached_value {
                debug!("serving data from cache for key: {:?}", cache_key);
                if let Err(send_error) = sender.send(AppEvent::CrateFetched(Ok(data.clone()))).await
                {
                    error!(
                        "unable to send crate info back to the async channel while fetching: '{}', error: {:?}",
                        dep_name.clone(),
                        send_error
                    );
                }
            } else {
                let client = reqwest::Client::new();
                let result = client
                    .get(&url)
                    .header("User-Agent", "cargo-lens")
                    .send()
                    .await;

                match result {
                    Ok(response) => {
                        // try to deserialize the json response
                        let json_result = response.json::<CrateResponse>().await;
                        match json_result {
                            Ok(crate_response) => {
                                let fetched_data = CrateFetchedData::new(
                                    crate_response,
                                    dep_name.clone(),
                                    dep_version,
                                );
                                // in this case we successfully deserialized the json data
                                // send it though sender to the channel
                                if let Err(send_error) = sender
                                    .send(AppEvent::CrateFetched(Ok(fetched_data.clone())))
                                    .await
                                {
                                    error!(
                                        "unable to send crate info back to the async channel while fetching: '{}', error: {:?}",
                                        dep_name.clone(),
                                        send_error
                                    );
                                }
                                // cache the response
                                cache.write().await.insert(cache_key, fetched_data);
                            }
                            Err(err) => {
                                // in this case we weren't able to deserialize the json data
                                // send the error though sender to the channel
                                error!(
                                    "JSON error while fetching: '{}', error: {:?}",
                                    dep_name, err
                                );
                                let send_result = sender
                                    .send(AppEvent::CrateFetched(Err(CratesError::Json(format!(
                                        "JSON error: {}",
                                        err
                                    )))))
                                    .await;
                                if let Err(send_error) = send_result {
                                    error!(
                                        "unable to send JSON error back to the async channel while fetching: '{}', error: {:?}",
                                        dep_name, send_error
                                    );
                                }
                            }
                        }
                    }
                    Err(err) => {
                        // in this case we weren't able to make successful HTTP call to the service API
                        // send the error though sender to the channel
                        error!(
                            "HTTP error while fetching: '{}', error: {:?}",
                            dep_name, err
                        );
                        let send_result = sender
                            .send(AppEvent::CrateFetched(Err(CratesError::Http(format!(
                                "HTTP error: {}",
                                err
                            )))))
                            .await;
                        if let Err(send_error) = send_result {
                            error!(
                                "unable to send HTTP error back to the async channel while fetching: '{}', error: {:?}",
                                dep_name, send_error
                            );
                        }
                    }
                }
            }
        });
        join_handle
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_crate_fetched_data_new() {
        let crate_info = CrateInfo {
            id: "foo".to_string(),
            name: "foo".to_string(),
            keywords: vec!["bar".to_string()],
            categories: vec!["baz".to_string()],
            max_stable_version: "1.0.0".to_string(),
            description: Some("desc".to_string()),
            homepage: Some("https://homepage".to_string()),
            documentation: Some("https://docs".to_string()),
            repository: Some("https://repo".to_string()),
        };
        let crate_response = CrateResponse {
            krate: crate_info,
            versions: vec![CrateVersionMetadata {
                id: 1,
                num: "1.0.0".to_string(),
            }],
        };
        let data = CrateFetchedData::new(
            crate_response.clone(),
            "foo".to_string(),
            "1.0.0".to_string(),
        );
        assert_eq!(data.crate_response.krate.name, "foo");
        assert_eq!(data.requested_dep_name, "foo");
        assert_eq!(data.requested_dep_version, "1.0.0");
    }

    #[test]
    fn test_crate_response_deserialization() {
        let json_data = json!({
            "crate": {
                "id": "foo",
                "name": "foo",
                "keywords": ["bar"],
                "categories": ["baz"],
                "max_stable_version": "1.0.0",
                "description": "desc",
                "homepage": "https://homepage",
                "documentation": "https://docs",
                "repository": "https://repo"
            },
            "versions": [
                { "id": 1, "num": "1.0.0" }
            ]
        });
        let crate_response: CrateResponse = serde_json::from_value(json_data).unwrap();
        assert_eq!(crate_response.krate.name, "foo");
        assert_eq!(crate_response.versions[0].num, "1.0.0");
    }

    #[test]
    fn test_crates_error_variants() {
        let err = CratesError::Http("network error".to_string());
        match err {
            CratesError::Http(msg) => assert_eq!(msg, "network error"),
            _ => panic!("Wrong variant"),
        }
    }

    #[tokio::test]
    async fn test_fetch_dependency_with_mock() {
        use httpmock::Method::GET;
        use httpmock::MockServer;
        use tokio::sync::mpsc;

        // Start a local mock server
        let server = MockServer::start();

        // Mock the crates.io API endpoint
        let mock = server.mock(|when, then| {
            when.method(GET).path("/foo");
            then.status(200)
                .header("content-type", "application/json")
                .json_body_obj(&serde_json::json!({
                    "crate": {
                        "id": "foo",
                        "name": "foo",
                        "keywords": ["bar"],
                        "categories": ["baz"],
                        "max_stable_version": "1.0.0",
                        "description": "desc",
                        "homepage": "https://homepage",
                        "documentation": "https://docs",
                        "repository": "https://repo"
                    },
                    "versions": [
                        { "id": 1, "num": "1.0.0" }
                    ]
                }));
        });

        let (tx, mut rx) = mpsc::channel(1);
        let crates = Crates::with_base_url(tx, server.url(""));
        crates.fetch_dependency("foo", "1.0.0").await.unwrap();

        // Receive the event
        if let Some(AppEvent::CrateFetched(Ok(data))) = rx.recv().await {
            assert_eq!(data.crate_response.krate.name, "foo");
        } else {
            panic!("Did not receive expected event");
        }

        mock.assert();
    }

    /// Tests that the cache is hit and prevents duplicate network calls.
    #[tokio::test]
    async fn test_fetch_dependency_cache_hit() {
        use httpmock::Method::GET;
        use httpmock::MockServer;
        use std::time::Duration;
        use tokio::sync::mpsc;
        use tokio::time::timeout;

        // Start a local mock server
        let server = MockServer::start();

        // Mock the crates.io API endpoint
        let mock = server.mock(|when, then| {
            when.method(GET).path("/foo");
            then.status(200)
                .header("content-type", "application/json")
                .json_body_obj(&serde_json::json!({
                    "crate": {
                        "id": "foo",
                        "name": "foo",
                        "keywords": ["bar"],
                        "categories": ["baz"],
                        "max_stable_version": "1.0.0",
                        "description": "desc",
                        "homepage": "https://homepage",
                        "documentation": "https://docs",
                        "repository": "https://repo"
                    },
                    "versions": [
                        { "id": 1, "num": "1.0.0" }
                    ]
                }));
        });

        let (tx, mut rx) = mpsc::channel(2);
        let crates = Crates::with_base_url(tx, server.url(""));

        // First fetch: should hit the mock server
        crates.fetch_dependency("foo", "1.0.0").await.unwrap();
        let data1 = timeout(Duration::from_secs(2), rx.recv()).await.unwrap();
        assert!(matches!(data1, Some(AppEvent::CrateFetched(Ok(_)))));
        // The mock should have been hit once
        assert_eq!(mock.calls(), 1);

        // Second fetch: should hit the cache, not the mock server
        crates.fetch_dependency("foo", "1.0.0").await.unwrap();
        let data2 = timeout(Duration::from_secs(2), rx.recv()).await.unwrap();
        assert!(matches!(data2, Some(AppEvent::CrateFetched(Ok(_)))));
        // The mock should still only have been hit once
        assert_eq!(
            mock.calls(),
            1,
            "Second fetch should be served from cache, not network"
        );
    }
}

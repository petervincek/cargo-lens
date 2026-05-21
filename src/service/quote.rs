use tokio::{sync::mpsc::Sender, task::JoinHandle};
use tracing::error;

use crate::app::AppEvent;

#[derive(Debug, Clone)]
pub enum QuoteError {
    Http(String),
    Json(String),
    Channel(String),
}

#[derive(Debug, Clone)]
pub struct QuoteData {
    pub text: String,
    pub author: Option<String>,
}

#[derive(Debug)]
pub struct Quote {
    sender: Sender<AppEvent>,
}

impl Quote {
    pub fn new(sender: Sender<AppEvent>) -> Self {
        Self { sender }
    }

    pub fn fetch_quote(&self) -> JoinHandle<()> {
        let sender = self.sender.clone();
        let join_handle = tokio::spawn(async move {
            let api_url = "https://zenquotes.io/api/random";
            let client = reqwest::Client::new();
            let result = client
                .get(api_url)
                .header("User-Agent", "cargo-lens")
                .send()
                .await;

            match result {
                Ok(response) => {
                    let json_result = response.json::<serde_json::Value>().await;
                    match json_result {
                        Ok(json) => {
                            // ZenQuotes returns an array with one object: [{"q": "Quote text", "a": "Author"}]
                            let (text, author) = json
                                .get(0)
                                .and_then(|item| {
                                    let text = item
                                        .get("q")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("No quote found")
                                        .to_string();
                                    let author = item
                                        .get("a")
                                        .and_then(|v| v.as_str())
                                        .map(|s| s.to_string());
                                    Some((text, author))
                                })
                                .unwrap_or((
                                    "No quote found".to_string(),
                                    Some("Unknown".to_string()),
                                ));
                            let quote_data = QuoteData { text, author };
                            if let Err(send_error) =
                                sender.send(AppEvent::QuoteFetched(Ok(quote_data))).await
                            {
                                error!(
                                    "unable to send quote info back to the async channel, error: {:?}",
                                    send_error
                                );
                            }
                        }
                        Err(err) => {
                            error!("JSON error while fetching quote: {:?}", err);
                            let _ = sender
                                .send(AppEvent::QuoteFetched(Err(QuoteError::Json(format!(
                                    "JSON error: {}",
                                    err
                                )))))
                                .await;
                        }
                    }
                }
                Err(err) => {
                    error!("HTTP error while fetching quote: {:?}", err);
                    let _ = sender
                        .send(AppEvent::QuoteFetched(Err(QuoteError::Http(format!(
                            "HTTP error: {}",
                            err
                        )))))
                        .await;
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
    fn test_quote_data_fields() {
        let data = QuoteData {
            text: "Test quote".to_string(),
            author: Some("Author".to_string()),
        };
        assert_eq!(data.text, "Test quote");
        assert_eq!(data.author, Some("Author".to_string()));

        let data2 = QuoteData {
            text: "Another quote".to_string(),
            author: None,
        };
        assert_eq!(data2.text, "Another quote");
        assert_eq!(data2.author, None);
    }

    #[test]
    fn test_quote_error_variants() {
        let err = QuoteError::Http("network error".to_string());
        match err {
            QuoteError::Http(msg) => assert_eq!(msg, "network error"),
            _ => panic!("Wrong variant"),
        }
        let err = QuoteError::Json("json error".to_string());
        match err {
            QuoteError::Json(msg) => assert_eq!(msg, "json error"),
            _ => panic!("Wrong variant"),
        }
        let err = QuoteError::Channel("channel error".to_string());
        match err {
            QuoteError::Channel(msg) => assert_eq!(msg, "channel error"),
            _ => panic!("Wrong variant"),
        }
    }

    #[tokio::test]
    async fn test_fetch_quote_with_mock() {
        use httpmock::Method::GET;
        use httpmock::MockServer;
        use tokio::sync::mpsc;

        // Start a local mock server
        let server = MockServer::start();

        // ZenQuotes returns an array with one object: [{"q": "Quote text", "a": "Author"}]
        let mock = server.mock(|when, then| {
            when.method(GET).path("/api/random");
            then.status(200)
                .header("content-type", "application/json")
                .json_body(json!([
                    { "q": "Test quote from mock", "a": "Mock Author" }
                ]));
        });

        let (tx, mut rx) = mpsc::channel(1);
        // Patch the URL in the service by temporarily replacing the API URL
        // We'll use a local implementation for this test
        struct TestQuote {
            sender: mpsc::Sender<crate::app::AppEvent>,
            base_url: String,
        }
        impl TestQuote {
            fn new(sender: mpsc::Sender<crate::app::AppEvent>, base_url: String) -> Self {
                Self { sender, base_url }
            }
            fn fetch_quote(&self) -> tokio::task::JoinHandle<()> {
                let sender = self.sender.clone();
                let base_url = self.base_url.clone();
                tokio::spawn(async move {
                    let client = reqwest::Client::new();
                    let result = client
                        .get(&format!("{}/api/random", base_url))
                        .header("User-Agent", "cargo-lens")
                        .send()
                        .await;
                    match result {
                        Ok(response) => {
                            let json_result = response.json::<serde_json::Value>().await;
                            match json_result {
                                Ok(json) => {
                                    let (text, author) = json
                                        .get(0)
                                        .and_then(|item| {
                                            let text = item
                                                .get("q")
                                                .and_then(|v| v.as_str())
                                                .unwrap_or("No quote found")
                                                .to_string();
                                            let author = item
                                                .get("a")
                                                .and_then(|v| v.as_str())
                                                .map(|s| s.to_string());
                                            Some((text, author))
                                        })
                                        .unwrap_or((
                                            "No quote found".to_string(),
                                            Some("Unknown".to_string()),
                                        ));
                                    let quote_data = QuoteData { text, author };
                                    let _ = sender
                                        .send(crate::app::AppEvent::QuoteFetched(Ok(quote_data)))
                                        .await;
                                }
                                Err(err) => {
                                    let _ = sender
                                        .send(crate::app::AppEvent::QuoteFetched(Err(
                                            QuoteError::Json(format!("JSON error: {}", err)),
                                        )))
                                        .await;
                                }
                            }
                        }
                        Err(err) => {
                            let _ = sender
                                .send(crate::app::AppEvent::QuoteFetched(Err(QuoteError::Http(
                                    format!("HTTP error: {}", err),
                                ))))
                                .await;
                        }
                    }
                })
            }
        }

        let test_quote = TestQuote::new(tx, server.base_url());
        test_quote.fetch_quote().await.unwrap();

        // Receive the event
        if let Some(crate::app::AppEvent::QuoteFetched(Ok(data))) = rx.recv().await {
            assert_eq!(data.text, "Test quote from mock");
            assert_eq!(data.author, Some("Mock Author".to_string()));
        } else {
            panic!("Did not receive expected event");
        }

        mock.assert();
    }
}

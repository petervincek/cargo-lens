use std::{fs::File, io::Read};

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
            // for demo purposes generate some random number to include it
            // in the quote
            let mut file = File::open("/dev/urandom").unwrap();
            let mut buf = [0u8; 8];
            file.read_exact(&mut buf).unwrap();
            let random_number = u64::from_ne_bytes(buf);
            let quote_data = QuoteData {
                text: String::from(format!("This is some quote - {}", random_number)),
                author: Some(String::from("John")),
            };
            if let Err(send_error) = sender.send(AppEvent::QuoteFetched(Ok(quote_data))).await {
                error!(
                    "unable to send quote info back to the async channel, error: {:?}",
                    send_error
                );
            }
        });
        join_handle
    }
}

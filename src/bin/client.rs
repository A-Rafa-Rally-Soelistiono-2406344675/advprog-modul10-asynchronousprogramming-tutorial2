// Copyright 2024 Google LLC
// SPDX-License-Identifier: Apache-2.0

use futures_util::sink::SinkExt;
use futures_util::stream::StreamExt;
use http::Uri;
use std::error::Error;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio_websockets::{ClientBuilder, Message};

const WEBSOCKET_URI: &str = "ws://127.0.0.1:8080";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let (mut ws_stream, _) = ClientBuilder::from_uri(Uri::from_static(WEBSOCKET_URI))
        .connect()
        .await?;

    println!("Rafa's Computer - connected to {WEBSOCKET_URI}");
    println!("Rafa's Computer - type a message and press enter");

    let stdin = tokio::io::stdin();
    let mut stdin = BufReader::new(stdin).lines();

    loop {
        tokio::select! {
            input = stdin.next_line() => {
                match input? {
                    Some(line) => {
                        ws_stream.send(Message::text(line)).await?;
                    }
                    None => break,
                }
            }
            incoming = ws_stream.next() => {
                match incoming {
                    Some(Ok(message)) if message.is_text() => {
                        println!("Rafa's Computer - From server: {}", message.as_text().unwrap_or_default());
                    }
                    Some(Ok(_)) => {}
                    Some(Err(err)) => return Err(Box::new(err) as Box<dyn Error + Send + Sync>),
                    None => break,
                }
            }
        }
    }

    Ok(())
}

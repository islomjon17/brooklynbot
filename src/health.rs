use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use crate::storage::Storage;

pub async fn serve(port: u16, storage: Storage) {
    let addr = format!("0.0.0.0:{port}");
    let listener = match TcpListener::bind(&addr).await {
        Ok(listener) => listener,
        Err(error) => {
            tracing::error!(%error, %addr, "Failed to bind healthcheck port");
            return;
        }
    };

    tracing::info!(%addr, "Healthcheck server started");
    let storage = Arc::new(storage);

    loop {
        match listener.accept().await {
            Ok((stream, _)) => {
                let storage = Arc::clone(&storage);
                tokio::spawn(async move {
                    if let Err(error) = handle_client(stream, storage).await {
                        tracing::debug!(%error, "Healthcheck request failed");
                    }
                });
            }
            Err(error) => tracing::warn!(%error, "Healthcheck accept failed"),
        }
    }
}

pub async fn probe(port: u16) -> Result<(), String> {
    let addr = format!("127.0.0.1:{port}");
    let mut stream = tokio::time::timeout(Duration::from_secs(3), TcpStream::connect(&addr))
        .await
        .map_err(|_| format!("healthcheck timed out connecting to {addr}"))?
        .map_err(|error| format!("healthcheck connect failed: {error}"))?;

    stream
        .write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .await
        .map_err(|error| format!("healthcheck write failed: {error}"))?;

    let mut buf = vec![0_u8; 256];
    let n = tokio::time::timeout(Duration::from_secs(3), stream.read(&mut buf))
        .await
        .map_err(|_| "healthcheck timed out reading response".to_string())?
        .map_err(|error| format!("healthcheck read failed: {error}"))?;

    let response = String::from_utf8_lossy(&buf[..n]);
    if response.starts_with("HTTP/1.1 200") {
        Ok(())
    } else {
        Err(format!(
            "healthcheck returned unexpected response: {response}"
        ))
    }
}

async fn handle_client(mut stream: TcpStream, storage: Arc<Storage>) -> std::io::Result<()> {
    let mut buf = [0_u8; 1024];
    let _ = stream.read(&mut buf).await?;

    let healthy = storage.ping().await.is_ok();
    let (status, body) = if healthy {
        ("200 OK", "ok")
    } else {
        ("503 Service Unavailable", "unhealthy")
    };

    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(response.as_bytes()).await
}

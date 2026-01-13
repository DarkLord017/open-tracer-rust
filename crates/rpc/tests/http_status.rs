use std::env;
use rpc::{client::RpcClient, methods};
use ethers_core::types::H256;
use futures_util::StreamExt;

#[tokio::test]
async fn test_http_status_streaming() {
    dotenvy::dotenv().ok();

    let client = RpcClient::new(env::var("RPC_URL").unwrap());
    let tx: H256 = env::var("TEST_TX")
        .unwrap()
        .parse()
        .expect("Invalid TX hash");
    let mut stream = methods::debug_trace_transaction(&client, tx)
        .await
        .expect("RPC error");
    let mut total_bytes = 0;
    while let Some(chunk) = stream.next().await {
        let bytes = chunk.expect("Stream chunk failed");
        total_bytes += bytes.len();
    }
    assert!(total_bytes > 0, "No bytes received from stream");
}
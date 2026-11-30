use std::time::Duration;

use bluefin_api::apis::account_data_api::{
    get_account_history_export, request_account_history_export,
};
use bluefin_api::apis::configuration::Configuration;
use bluefin_api::models::{HistoryExport, HistoryExportStatus, LoginRequest};
use bluefin_pro::prelude::*;
use chrono::Utc;
use hex::FromHex;
use sui_sdk_types::SignatureScheme;
type Error = Box<dyn std::error::Error>;
type Result<T> = std::result::Result<T, Error>;

/// Queues an account history export, then polls it until it is ready or has failed.
async fn export_history(auth_token: &str) -> Result<HistoryExport> {
    let configuration = Configuration {
        base_path: account::testnet::URL.into(),
        bearer_access_token: Some(auth_token.into()),
        ..Configuration::new()
    };

    println!("Requesting export...");
    let response = request_account_history_export(&configuration).await?;
    let id = response.id.to_string();
    println!("Export {id} is {:?}", response.status);

    loop {
        let export = get_account_history_export(&configuration, &id).await?;
        match export.status {
            HistoryExportStatus::HistoryExportStatusReady => return Ok(export),
            HistoryExportStatus::HistoryExportStatusFailed => {
                return Err(format!("export {id} failed").into());
            }
            status => {
                println!("Export {id} is {status:?}, checking again in 5s...");
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let environment = Environment::Staging;
    let test_account_address = environment.test_keys().unwrap().address;
    let login_request = LoginRequest::new(
        test_account_address.into(),
        Utc::now().timestamp_millis(),
        auth::audience(environment).into(),
    );

    let signature = login_request.signature(
        SignatureScheme::Ed25519,
        PrivateKey::from_hex(environment.test_keys().unwrap().private_key)?,
    )?;

    let auth_token = login_request
        .authenticate(&signature, environment)
        .await?
        .access_token;

    let export = export_history(&auth_token).await?;

    // The presigned URL lets anyone download the export until it expires, so it is not printed.
    println!(
        "Export {} is ready: {} rows, {} bytes, download link present: {}",
        export.id,
        export.row_count.unwrap_or_default(),
        export.size_bytes.unwrap_or_default(),
        export.url.is_some(),
    );

    Ok(())
}

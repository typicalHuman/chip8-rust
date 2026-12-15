// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 typicalHuman

use actually_beep::beep_with_hz_and_millis;
use error_iter::ErrorIter as _;
use log::error;

pub fn log_error<E: std::error::Error + 'static>(method_name: &str, err: E) {
    error!("{method_name}() failed: {err}");
    for source in err.sources().skip(1) {
        error!("  Caused by: {source}");
    }
}

pub async fn async_beep(hz: u32, millis: u32) -> Result<(), tokio::task::JoinError> {
    tokio::task::spawn_blocking(move || {
        let _ = beep_with_hz_and_millis(hz, millis);
    })
    .await
}

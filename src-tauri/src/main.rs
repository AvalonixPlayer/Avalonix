// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{thread, time::Duration};

use avalonix_api::logger::fatal;
use avalonix_lib;

#[tokio::main]
async fn main() {
    avalonix_lib::run().await.map_err(|err| fatal(err)).unwrap();
}

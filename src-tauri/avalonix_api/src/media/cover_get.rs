use std::{fs, path::PathBuf};

use anyhow::Result;
use rustc_serialize::base64::{MIME, ToBase64};

pub static ALBUM_COVER: usize = 0;
pub static TRACK_BANNER: usize = 1;

pub trait CoverGet {
    fn get_cover_as_uri(&self, index: usize) -> String;
}

impl CoverGet for PathBuf {
    fn get_cover_as_uri(&self, _: usize) -> String {
        let path = self.to_str().unwrap().to_string();
        match fs::read(path) {
            Ok(data) => {
                let bs64 = data.to_base64(MIME);
                format!("data:image/png;base64,{}", bs64)
            }
            Err(err) => err.to_string(),
        }
    }
}

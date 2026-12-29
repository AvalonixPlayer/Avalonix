use std::{
    fs,
    sync::{Arc, Mutex, RwLock},
    thread,
    time::Duration,
};

use anyhow::Result;
use better_sms::mutex::MutexWork;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt, Interest},
    net::{TcpListener, TcpStream},
    task::JoinHandle,
};

use crate::{
    disk::{
        db::DB,
        disk_paths::{create_tcp_addr_file, tcp_addr},
    },
    logger::{debug, error},
    media::play_queue::PlayQueue,
};

pub async fn handle_stream(
    mut socket: TcpStream,
    db: Arc<RwLock<DB>>,
    queue: Arc<Mutex<PlayQueue>>,
) -> Result<()> {
    let mut path = String::new();

    socket.read_to_string(&mut path).await?;

    let path = path.trim().to_string();
    if path.is_empty() {
        return Ok(());
    }

    tokio::task::spawn_blocking(move || {
        let db_guard = db.read().unwrap();
        if let Ok(tracks) = db_guard.add_temporary_tracks(&path) {
            let mut queue_guard = queue.lock_unw();
            if let Err(err) = queue_guard.add_tracks(tracks) {
                error(err);
            }
        }
    })
    .await?;

    Ok(())
}

pub async fn run_listener(
    db: &Arc<RwLock<DB>>,
    queue: &Arc<Mutex<PlayQueue>>,
) -> Result<JoinHandle<()>> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    create_tcp_addr_file(&addr.to_string())?;

    let db_clone = db.clone();
    let queue_clone = queue.clone();
    let handle = tokio::spawn(async move {
        let db = db_clone;
        let queue = queue_clone;
        loop {
            match listener.accept().await {
                Err(err) => {
                    error(err);
                }
                Ok((stream, _socket_addr)) => {
                    let db = db.clone();
                    let queue = queue.clone();
                    tokio::spawn(async move {
                        if let Err(err) = handle_stream(stream, db, queue).await {
                            error(err);
                        }
                    });
                }
            }
        }
    });
    Ok(handle)
}

pub async fn run_stream() -> Result<TcpStream> {
    let tcp_addr = tcp_addr()?;
    let stream = TcpStream::connect(tcp_addr).await?;
    Ok(stream)
}

pub async fn send_data<P: AsRef<str>>(stream: &mut TcpStream, data: P) -> Result<()> {
    stream
        .write_all(data.as_ref().to_string().as_bytes())
        .await?;
    Ok(())
}

use std::{
    fs,
    sync::{Arc, Mutex, RwLock},
    thread,
    time::Duration,
};

use anyhow::Result;
use better_sms::mutex::MutexWork;
use tokio::{
    io::{AsyncWriteExt, Interest},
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
    socket: TcpStream,
    db: Arc<RwLock<DB>>,
    queue: Arc<Mutex<PlayQueue>>,
) -> Result<()> {
    loop {
        let ready = socket
            .ready(Interest::READABLE | Interest::WRITABLE)
            .await?;
        if ready.is_readable() {
            let mut data = vec![0; 1024];
            match socket.try_read(&mut data) {
                Ok(0) => {
                    break;
                }
                Ok(n) => {
                    let path = String::from_utf8_lossy(&data[..n]).to_string();
                    let db = db.read().unwrap();
                    if let Ok(tracks) = db.add_temporary_tracks(path.trim()) {
                        let mut queue_guard = queue.lock_unw();
                        _ = queue_guard.add_tracks(tracks).map_err(|err| error(err));
                    }

                    break;
                }
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    continue;
                }
                _ => {
                    break;
                }
            }
        }
    }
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
                    _ = handle_stream(stream, db.clone(), queue.clone())
                        .await
                        .inspect_err(|err| error(err));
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

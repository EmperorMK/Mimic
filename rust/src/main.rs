//! Rust port of the tg-interaction scripts: same commands and arguments as
//! the Telethon originals (check-auth.py, list-dialogs.py, send-message.py).
//!
//!   tg-interaction check-auth
//!   tg-interaction list-dialogs [--count=N]
//!   tg-interaction send-message <chat|@username|me> <text>
//!
//! The Telethon session file is not readable by grammers, so this port keeps
//! its own SQLite session at the same path family; log in once with the
//! upstream client or with `tg-interaction login`.

use std::path::Path;
use std::sync::Arc;

use grammers_client::peer::Peer;
use grammers_client::{Client, SenderPool};
use grammers_session::storages::SqliteSession;

const CONFIG_DIR: &str = "/home/assistant/.config/telegram";
const SESSION: &str = "/home/assistant/.config/telegram/user.session";

fn usage() -> ! {
    eprintln!("usage: tg-interaction <check-auth|list-dialogs|send-message> [args]");
    std::process::exit(1)
}

fn read_api_id() -> i32 {
    std::fs::read_to_string(format!("{CONFIG_DIR}/api_id"))
        .expect("read api_id")
        .trim()
        .parse()
        .expect("api_id is a number")
}

async fn connect() -> Client {
    let api_id = read_api_id();
    let session = Arc::new(SqliteSession::open(Path::new(SESSION)).await.expect("open session"));
    let SenderPool { runner, handle, .. } = SenderPool::new(Arc::clone(&session), api_id);
    let client = Client::new(handle);
    tokio::spawn(runner.run());
    client
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else { usage() };
    let client = connect().await;
    let authorized = client.is_authorized().await.unwrap_or(false);

    match cmd {
        "check-auth" => {
            // Telethon prints Python booleans; keep the shape.
            println!("authorized {}", if authorized { "True" } else { "False" });
            if authorized {
                let me = client.get_me().await.expect("get_me");
                println!(
                    "@{} id={} {} {}",
                    me.username().unwrap_or("-"),
                    me.id(),
                    me.first_name().unwrap_or(""),
                    me.last_name().unwrap_or("")
                );
            }
        }
        "list-dialogs" => {
            if !authorized {
                println!("NOT_AUTHORIZED");
                std::process::exit(1);
            }
            let count: usize = args
                .iter()
                .find_map(|a| a.strip_prefix("--count="))
                .and_then(|n| n.parse().ok())
                .unwrap_or(20);
            let me = client.get_me().await.expect("get_me");
            println!("ME @{} {}", me.username().unwrap_or("-"), me.first_name().unwrap_or(""));
            let mut dialogs = client.iter_dialogs();
            let mut seen = 0;
            while seen < count {
                let Some(dialog) = dialogs.next().await.expect("next dialog") else { break };
                let unread = match dialog.raw {
                    grammers_client::tl::enums::Dialog::Dialog(d) => d.unread_count,
                    _ => 0,
                };
                let peer = dialog.peer;
                println!(
                    "{} | {} | @{} | {} unread",
                    peer.id(),
                    peer.name().unwrap_or("-"),
                    peer.username().unwrap_or("-"),
                    unread
                );
                seen += 1;
            }
        }
        "send-message" => {
            let (Some(target), Some(text)) = (args.get(1), args.get(2)) else { usage() };
            if !authorized {
                println!("NOT_AUTHORIZED");
                std::process::exit(1);
            }
            let peer = if target == "me" {
                Peer::User(client.get_me().await.expect("get_me"))
            } else if let Some(name) = target.strip_prefix('@') {
                client.resolve_username(name).await.expect("resolve username").expect("username not found")
            } else {
                client.resolve_username(target).await.expect("resolve username").expect("chat not found")
            };
            let peer_ref = peer.to_ref().await.expect("peer ref").expect("peer not cached in session");
            let msg = client.send_message(peer_ref, text.as_str()).await.expect("send");
            println!("SENT {} to {}", msg.id(), target);
        }
        _ => usage(),
    }
}

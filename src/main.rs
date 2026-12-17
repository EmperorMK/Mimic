mod config;

use std::collections::HashSet;
use std::io::Write;
use std::sync::Arc;

use anyhow::Context;
use grammers_client::peer::Peer;
use grammers_client::{Client, SenderPool, SignInError, tl};
use grammers_session::storages::SqliteSession;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("");
    match cmd {
        "check-auth" | "login" | "list-dialogs" | "send-message" | "leave" | "list-bots" | "block" => {}
        _ => {
            eprintln!("usage: mimic <check-auth|login|list-dialogs [count]|list-bots [count]|send-message <chat> <text...>|leave <id...>|block <id...>>");
            std::process::exit(2);
        }
    }
    let cfg = config::Config::resolve()?;

    let session = Arc::new(SqliteSession::open(&cfg.session_path).await?);
    let SenderPool { runner, handle, .. } = SenderPool::new(Arc::clone(&session), cfg.api_id);
    let client = Client::new(handle);
    let _runner = tokio::spawn(runner.run());

    let result = match cmd {
        "check-auth" => check_auth(&client).await,
        "login" => login(&client, &cfg).await,
        "list-dialogs" => {
            let count = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(20);
            list_dialogs(&client, count).await
        }
        "send-message" => send_message(&client, &args).await,
        "leave" => leave(&client, &args[1..]).await,
        "list-bots" => {
            let count = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(100);
            list_bots(&client, count).await
        }
        "block" => block(&client, &args[1..]).await,
        _ => unreachable!(),
    };

    client.disconnect();
    result
}

async fn check_auth(client: &Client) -> anyhow::Result<()> {
    let authorized = client.is_authorized().await?;
    println!("authorized {authorized}");
    if authorized {
        let me = client.get_me().await?;
        println!(
            "@{} id={} {} {}",
            me.username().unwrap_or("-"),
            me.id(),
            me.first_name().unwrap_or("-"),
            me.last_name().unwrap_or("")
        );
    }
    Ok(())
}

async fn login(client: &Client, cfg: &config::Config) -> anyhow::Result<()> {
    if client.is_authorized().await? {
        println!("already authorized");
        return Ok(());
    }
    let phone = cfg.phone()?;
    let token = client.request_login_code(&phone, &cfg.api_hash).await?;
    println!("login code sent to Telegram; enter it here (NOT in a Telegram chat):");
    let code = read_line("code: ")?;
    let user = match client.sign_in(&token, &code).await {
        Ok(user) => user,
        Err(SignInError::PasswordRequired(password_token)) => {
            let hint = password_token.hint().unwrap_or("-");
            println!("2FA password required (hint: {hint}); enter it here:");
            let password = read_line("password: ")?;
            client
                .check_password(password_token, password.as_bytes())
                .await
                .map_err(|e| anyhow::anyhow!("2FA password check failed: {e}"))?
        }
        Err(e) => return Err(anyhow::anyhow!("sign-in failed: {e}")),
    };
    println!("signed in as @{}", user.username().unwrap_or("-"));
    Ok(())
}

async fn list_dialogs(client: &Client, count: usize) -> anyhow::Result<()> {
    if !client.is_authorized().await? {
        println!("NOT_AUTHORIZED");
        return Ok(());
    }
    let me = client.get_me().await?;
    println!("ME @{} {}", me.username().unwrap_or("-"), me.first_name().unwrap_or("-"));

    let mut dialogs = client.iter_dialogs();
    let mut shown = 0;
    while let Some(dialog) = dialogs.next().await? {
        let p = &dialog.peer;
        println!("{} | {}", p.id(), p.name().unwrap_or("-"));
        shown += 1;
        if shown >= count {
            break;
        }
    }
    Ok(())
}

async fn send_message(client: &Client, args: &[String]) -> anyhow::Result<()> {
    if args.len() < 3 {
        eprintln!("usage: mimic send-message <chat or @username> <text...>");
        std::process::exit(1);
    }
    if !client.is_authorized().await? {
        println!("NOT_AUTHORIZED");
        std::process::exit(1);
    }
    let target = &args[1];
    let text = args[2..].join(" ");

    let peer_ref = if target == "me" {
        Peer::User(client.get_me().await?)
            .to_ref()
            .await
            .map_err(|e| anyhow::anyhow!("{e}"))?
            .ok_or_else(|| anyhow::anyhow!("could not resolve own peer"))?
    } else {
        let name = target.trim_start_matches('@');
        client
            .resolve_username(name)
            .await?
            .with_context(|| format!("no such username: {name}"))?
            .to_ref()
            .await
            .map_err(|e| anyhow::anyhow!("{e}"))?
            .ok_or_else(|| anyhow::anyhow!("could not resolve peer for {name}"))?
    };

    let msg = client.send_message(peer_ref, text.as_str()).await?;
    println!("SENT {} to {}", msg.id(), target);
    Ok(())
}

fn is_bot(user: &grammers_client::peer::User) -> bool {
    match &user.raw {
        tl::enums::User::User(u) => u.bot,
        tl::enums::User::Empty(_) => false,
    }
}

async fn list_bots(client: &Client, count: usize) -> anyhow::Result<()> {
    if !client.is_authorized().await? {
        println!("NOT_AUTHORIZED");
        std::process::exit(1);
    }
    let mut dialogs = client.iter_dialogs();
    let mut n = 0;
    while let Some(dialog) = dialogs.next().await? {
        if let Peer::User(user) = &dialog.peer {
            if is_bot(user) {
                n += 1;
                println!("{} | {}", user.id(), dialog.peer.name().unwrap_or("-"));
                if n >= count {
                    break;
                }
            }
        }
    }
    Ok(())
}

async fn block(client: &Client, ids: &[String]) -> anyhow::Result<()> {
    if ids.is_empty() {
        eprintln!("usage: mimic block <id...>");
        std::process::exit(1);
    }
    if !client.is_authorized().await? {
        println!("NOT_AUTHORIZED");
        std::process::exit(1);
    }
    let mut wanted: HashSet<String> = ids.iter().cloned().collect();
    let mut dialogs = client.iter_dialogs();
    while let Some(dialog) = dialogs.next().await? {
        let peer = &dialog.peer;
        let key = peer.id().to_string();
        if !wanted.remove(&key) {
            continue;
        }
        let name = peer.name().unwrap_or("-").to_string();
        let Peer::User(user) = peer else {
            println!("SKIP {key} {name}: not a user/bot");
            continue;
        };
        let raw = match &user.raw {
            tl::enums::User::User(u) => u.clone(),
            tl::enums::User::Empty(_) => {
                println!("SKIP {key} {name}: empty user");
                continue;
            }
        };
        let input = tl::enums::InputPeer::User(tl::types::InputPeerUser {
            user_id: raw.id,
            access_hash: raw.access_hash.unwrap_or(0),
        });
        match client
            .invoke(&tl::functions::contacts::Block { my_stories_from: false, id: input })
            .await
        {
            Ok(_) => println!("BLOCKED {key} {name}"),
            Err(e) => println!("BLOCK FAILED {key} {name}: {e}"),
        }
        match user.to_ref().await {
            Ok(Some(peer_ref)) => match client.delete_dialog(peer_ref).await {
                Ok(()) => println!("DELETED {key} {name}"),
                Err(e) => println!("DELETE FAILED {key} {name}: {e}"),
            },
            Ok(None) => println!("SKIP {key} {name}: no peer ref"),
            Err(e) => println!("SKIP {key} {name}: {e}"),
        }
        if wanted.is_empty() {
            break;
        }
    }
    for id in wanted {
        println!("NOT FOUND {id}");
    }
    Ok(())
}

async fn leave(client: &Client, ids: &[String]) -> anyhow::Result<()> {
    if ids.is_empty() {
        eprintln!("usage: mimic leave <id...>");
        std::process::exit(1);
    }
    if !client.is_authorized().await? {
        println!("NOT_AUTHORIZED");
        std::process::exit(1);
    }
    let mut wanted: HashSet<String> = ids.iter().cloned().collect();
    let mut dialogs = client.iter_dialogs();
    while let Some(dialog) = dialogs.next().await? {
        let peer = &dialog.peer;
        let key = peer.id().to_string();
        if wanted.remove(&key) {
            let name = peer.name().unwrap_or("-").to_string();
            match peer.to_ref().await {
                Ok(Some(peer_ref)) => match client.delete_dialog(peer_ref).await {
                    Ok(()) => println!("LEFT {key} {name}"),
                    Err(e) => println!("FAILED {key} {name}: {e}"),
                },
                Ok(None) => println!("SKIP {key} {name}: no peer ref"),
                Err(e) => println!("SKIP {key} {name}: {e}"),
            }
        }
        if wanted.is_empty() {
            break;
        }
    }
    for id in wanted {
        println!("NOT FOUND {id}");
    }
    Ok(())
}

fn read_line(prompt: &str) -> anyhow::Result<String> {
    print!("{prompt}");
    std::io::stdout().flush()?;
    let mut line = String::new();
    std::io::stdin().read_line(&mut line)?;
    Ok(line.trim().to_string())
}

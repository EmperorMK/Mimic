mod config;

use std::io::Write;
use std::sync::Arc;

use anyhow::Context;
use grammers_client::peer::Peer;
use grammers_client::{Client, SenderPool, SignInError};
use grammers_session::storages::SqliteSession;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("");
    match cmd {
        "check-auth" | "login" | "list-dialogs" | "send-message" => {}
        _ => {
            eprintln!("usage: mimic <check-auth|login|list-dialogs [count]|send-message <chat> <text...>>");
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

fn read_line(prompt: &str) -> anyhow::Result<String> {
    print!("{prompt}");
    std::io::stdout().flush()?;
    let mut line = String::new();
    std::io::stdin().read_line(&mut line)?;
    Ok(line.trim().to_string())
}

use serde::Deserialize;
use std::{thread, time::Duration};

#[derive(Deserialize)]
struct Cfg {
    link: String,
    #[serde(rename = "UpInterval")]   up: u64,
    #[serde(rename = "DownInterval")] down: u64,
    #[serde(rename = "LineUserID")]   uid: String,
}

fn main() {
    let c: Cfg = serde_json::from_str(&std::fs::read_to_string("settings.json")
        .expect("read settings.json")).expect("parse settings.json");
    let token = std::fs::read_to_string("secret").expect("read secret").trim().to_string();
    assert!(!c.link.is_empty(), "link is empty");
    println!("Monitoring {} | up={}m down={}m", c.link, c.up, c.down);

    let mut was_up: Option<bool> = None;
    loop {
        let up = ureq::get(&c.link).timeout(Duration::from_secs(10))
            .call().map(|r| r.status() < 400).unwrap_or(false);
        println!("[{}] {}", now(), if up { "UP" } else { "DOWN" });

        let changed = was_up.map_or(true, |w| w != up);
        if changed {
            let t = now();
            let msg = match (was_up, up) {
                (None, true)     => format!("{t}\n📡 Monitor started - Server UP"),
                (None, false)    => format!("{t}\n📡 Monitor started - Server DOWN"),
                (Some(_), true)  => format!("{t}\n✅ Server is UP"),
                (Some(_), false) => format!("{t}\n🔴 Server is DOWN"),
            };
            println!("> {}", msg.replace('\n', " | "));
            if !token.is_empty() && !c.uid.is_empty() { notify(&token, &c.uid, &msg); }
        }
        was_up = Some(up);
        thread::sleep(Duration::from_secs(if up { c.up } else { c.down } * 60));
    }
}

fn notify(token: &str, uid: &str, msg: &str) {
    let body = serde_json::json!({"to":uid,"messages":[{"type":"text","text":msg}]});
    match ureq::post("https://api.line.me/v2/bot/message/push")
        .set("Authorization", &format!("Bearer {token}"))
        .send_json(body) {
        Ok(_)  => println!("[{}] LINE sent OK", now()),
        Err(e) => println!("[{}] LINE error: {e}", now()),
    }
}

fn now() -> String {
    let tz = chrono::FixedOffset::east_opt(7 * 3600).unwrap();
    chrono::Utc::now().with_timezone(&tz).format("%d/%m/%Y | %H:%M").to_string()
}

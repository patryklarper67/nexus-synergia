use anyhow::{bail, ensure, Context, Result};
use chrono::Timelike;
use ksni::TrayMethods;
use nexus::*;
use serde_json::json;
use std::{
    fs::File,
    io::Read,
    os::unix::process::CommandExt,
    process::{Command, Stdio},
    thread,
};
struct Tray;
fn open(arg: &str) {
    let _ = thread::spawn({
        let a = arg.to_owned();
        move || {
            let _ = Command::new(launcher()).arg(a).status();
        }
    });
}
impl ksni::Tray for Tray {
    fn id(&self) -> String {
        "nexus".into()
    }
    fn title(&self) -> String {
        "NEXUS".into()
    }
    fn icon_name(&self) -> String {
        "pl.nexus.Synergia".into()
    }
    fn activate(&mut self, _: i32, _: i32) {
        open("--toggle")
    }
    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        [
            ("Przegląd", "--overview"),
            ("Oceny", "--grades"),
            ("Odśwież", "--sync"),
            ("Zamknij zasobnik", "exit"),
        ]
        .into_iter()
        .map(|(h, a)| {
            ksni::menu::StandardItem {
                label: h.into(),
                activate: Box::new(move |_| {
                    if a == "exit" {
                        std::process::exit(0)
                    } else {
                        open(a)
                    }
                }),
                ..Default::default()
            }
            .into()
        })
        .collect()
    }
}
fn escape(s: &str) -> String {
    s.chars()
        .take(240)
        .collect::<String>()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
fn notify(c: &rusqlite::Connection) -> Result<()> {
    let pref: Pref = read(c, "pref")?;
    let list = events(c, true)?;
    if list.is_empty() {
        return Ok(());
    }
    let actions = Command::new("gdbus")
        .args([
            "call",
            "--session",
            "--dest",
            "org.freedesktop.Notifications",
            "--object-path",
            "/org/freedesktop/Notifications",
            "--method",
            "org.freedesktop.Notifications.GetCapabilities",
        ])
        .output()
        .is_ok_and(|o| String::from_utf8_lossy(&o.stdout).contains("actions"));
    let mut jobs = Vec::new();
    for (index, e) in list.iter().enumerate() {
        if pref.quiet(chrono::Local::now().hour() as i64)
            || !e.unread
            || pref.on(&format!("mute:{}", e.section))
        {
            c.execute("UPDATE events SET pending=0 WHERE id=?", [e.id])?;
            continue;
        }
        if index > 4 {
            break;
        }
        let (h, b, section) = if index == 4 && list.len() > 5 {
            (
                "NEXUS".into(),
                format!("Jeszcze {} zmian w dzienniku", list.len() - 4),
                "history",
            )
        } else if !pref.on("show") {
            (
                "NEXUS".into(),
                "Nowa aktywność w dzienniku".into(),
                e.section.as_str(),
            )
        } else {
            (escape(&e.title), escape(&e.body), e.section.as_str())
        };
        let mut cmd = Command::new("timeout");
        cmd.args([
            "18s",
            "notify-send",
            "-a",
            "NEXUS",
            "-i",
            "pl.nexus.Synergia",
            "-t",
            "12000",
            "-h",
            if pref.on("sound") {
                "string:sound-name:message-new-instant"
            } else {
                "boolean:suppress-sound:true"
            },
        ]);
        if actions {
            cmd.args(["-A", "default=Otwórz"]);
        }
        let child = cmd.args(["--", &h, &b]).stdout(Stdio::piped()).spawn()?;
        jobs.push((child, section.to_owned(), e.id, index == 4));
    }
    let mut failed = false;
    for (proc, section, id, summary) in jobs {
        let output = proc.wait_with_output()?;
        if output.status.success() || output.status.code() == Some(124) {
            c.execute(
                "UPDATE events SET pending=0 WHERE id=?1 OR (?2 AND id<=?1)",
                rusqlite::params![id, summary],
            )?;
            if String::from_utf8_lossy(&output.stdout).trim() == "default" {
                let flag = format!("--{section}");
                if !Command::new("systemd-run")
                    .args(["--user", "--quiet", "--collect", "--no-block"])
                    .arg(launcher())
                    .arg(&flag)
                    .status()
                    .is_ok_and(|s| s.success())
                {
                    Command::new(launcher())
                        .arg(&flag)
                        .spawn()
                        .context("Nie udało się otworzyć okna")?;
                }
            }
        } else {
            failed = true
        }
    }
    ensure!(
        !failed,
        "Serwer powiadomień nie przyjął wpisu. Ponowienie przy następnym odświeżeniu."
    );
    Ok(())
}
fn export(d: &Data, path: &str) -> Result<()> {
    let f = File::create_new(path).context("Wybierz nową nazwę pliku CSV")?;
    let mut csv = csv::WriterBuilder::new().delimiter(b';').from_writer(f);
    csv.write_record([
        "Przedmiot",
        "Ocena",
        "Waga",
        "Semestr",
        "Data",
        "Kategoria",
        "Komentarz",
        "Nauczyciel",
        "ID",
        "Poprawia",
        "Rodzaj",
    ])?;
    for i in d.grades() {
        let fields = [
            &i.subject,
            &i.value,
            &i.weight.to_string(),
            &i.sem.to_string(),
            &i.date,
            &i.name,
            &i.body,
            &i.teacher,
            &i.id,
            &i.replaces,
            &i.kind,
        ];
        csv.write_record(fields.into_iter().map(|s| {
            if s.trim_start().starts_with(['=', '+', '-', '@']) {
                format!("'{s}")
            } else {
                s.clone()
            }
        }))?;
    }
    csv.flush()?;
    Ok(())
}
fn configure_timer(period: i64) -> Result<()> {
    let calendar = match period {
        120 => "*-*-* 00/2:00:00".to_string(),
        60 => "hourly".to_string(),
        1 | 2 | 3 | 4 | 5 | 6 | 10 | 12 | 15 | 20 | 30 => format!("*-*-* *:00/{period}:00"),
        _ => bail!("Nieobsługiwany odstęp"),
    };
    let conf = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::PathBuf::from(std::env::var_os("HOME").unwrap()).join(".config")
        })
        .join("systemd/user/nexus.timer.d");
    std::fs::create_dir_all(&conf)?;
    std::fs::write(
        conf.join("interval.conf"),
        format!("[Timer]\nOnCalendar=\nOnCalendar={calendar}\n"),
    )?;
    for args in [
        vec!["daemon-reload"],
        vec!["enable", "nexus.timer"],
        vec!["restart", "nexus.timer"],
    ] {
        ensure!(
            Command::new("systemctl")
                .arg("--user")
                .args(args)
                .status()?
                .success(),
            "Nie udało się uruchomić timera"
        );
    }
    Ok(())
}
fn main() {
    harden();
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
fn run() -> Result<()> {
    let mut args: Vec<_> = std::env::args().skip(1).collect();
    let demo = args.iter().any(|a| a == "--demo");
    args.retain(|a| a != "--demo");
    let a = args.first().map(String::as_str).unwrap_or("--overview");
    let key = args.get(1).map(String::as_str).unwrap_or("");
    if a == "--version" {
        println!("NEXUS {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if a == "--help" {
        println!("NEXUS [--demo] [--toggle|--sync|--grades|--schedule|--messages|--settings|--status|--test-notification|--widget|--tray|--quit|--export PLIK|--json average|next-lesson|notifications|attendance]");
        return Ok(());
    }
    if a == "--install-timer" && !demo {
        return configure_timer(key.parse()?);
    }
    if a == "--test-notification" {
        let probe = notification_probe()?;
        notify(&probe)?;
        ensure!(events(&probe, true)?.is_empty(), "Nie dostarczono testu");
        return Ok(());
    }
    if a == "--tray" {
        ensure!(!demo, "Zasobnik obsługuje konto główne");
        return tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?
            .block_on(async {
                let _handle = Tray.spawn().await?;
                std::future::pending::<Result<()>>().await
            });
    }
    if matches!(a, "--toggle" | "--widget" | "--quit" | "--login")
        || PAGES.iter().any(|p| a.strip_prefix("--") == Some(p.0))
    {
        let mut cmd = Command::new(exe("nexus-gtk"));
        if demo {
            cmd.arg("demo");
        }
        cmd.arg(a.trim_start_matches('-'));
        return Err(cmd.exec().into());
    }
    let c = db(demo)?;
    let d: Data = read(&c, "data")?;
    let p: Pref = read(&c, "pref")?;
    match a {
        "--json" => {
            let v = match key {
                "average" => {
                    let x = overall(d.grades(), &p, 0);
                    json!({"text":fmt(x),"average":x,"tooltip":"Średnia ze średnich"})
                }
                "next-lesson" => {
                    let x = d.next();
                    json!({"text":x.map(|i|format!("{} · {}",i.start,i.subject)).unwrap_or_default(),"lesson":x})
                }
                "notifications" => {
                    let count = events(&c, false)?.iter().filter(|e| e.unread).count();
                    json!({"text":count.to_string(),"count":count,"messages":d.unread(),"grades":newgrades(&c)})
                }
                "attendance" => {
                    let x = d.attendance("");
                    json!({"text":format!("{}%",fmt(x)),"attendance":x})
                }
                _ => bail!("Nieznany klucz JSON"),
            };
            println!("{v}")
        }
        "--status" => {
            println!(
                "{} · {}\n{}\n{}",
                if demo { "DEMO" } else { "NEXUS" },
                stamp(d.time),
                get(&c, "error")?.unwrap_or_default(),
                d.warnings.join(", ")
            );
        }
        "--export" => export(&d, key)?,
        "--sync" | "--timer" | "--authenticate" | "--message" | "--erase" => {
            ensure!(!demo, "Tryb demonstracyjny jest odłączony od sieci");
            let file = File::options()
                .create(true)
                .truncate(false)
                .write(true)
                .open(dir(false).join("worker.lock"))?;
            file.try_lock().context("Synchronizacja już trwa")?;
            if a == "--erase" {
                if !d.account.is_empty() || get(&c, "key_saved")?.is_some() {
                    api::forget()?
                }
                drop(c);
                for name in [
                    "local.db",
                    "local.db-shm",
                    "local.db-wal",
                    "local.db-journal",
                    "worker.lock",
                ] {
                    let path = dir(false).join(name);
                    if path.exists() {
                        std::fs::remove_file(path)?
                    }
                }
                return Ok(());
            }
            if a == "--timer" && d.time == 0 {
                return Ok(());
            }
            let retry = read::<i64>(&c, "retry")?;
            if a == "--timer" && (retry > now() || get(&c, "blocked")?.as_deref() == Some("1")) {
                return Ok(());
            }
            if retry > now() && get(&c, "error")?.unwrap_or_default().starts_with("Limit") {
                bail!("Kolejna próba po {}", stamp(retry))
            }
            let login = if a == "--authenticate" {
                let mut input = String::new();
                std::io::stdin().read_to_string(&mut input)?;
                Some(serde_json::from_str(&input).context("Błędny formularz")?)
            } else {
                None
            };
            let result = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()?
                .block_on(api::sync(&c, login, (a == "--message").then_some(key)));
            if let Err(e) = result {
                let msg = e.to_string();
                put(&c, "error", &msg)?;
                let failures = (read::<i64>(&c, "fail")? + 1).min(7);
                save(&c, "fail", &failures)?;
                let seconds = if msg.starts_with("Limit") {
                    msg.split_whitespace()
                        .last()
                        .and_then(|s| s.parse().ok())
                        .unwrap_or(900)
                } else {
                    (300 << failures).min(14400)
                };
                save(&c, "retry", &(now() + seconds))?;
                if msg.contains("weryfikac")
                    || msg.contains("odrzucone")
                    || msg == "Wymagane logowanie"
                {
                    put(&c, "blocked", "1")?
                }
                return Err(e);
            }
            put(&c, "blocked", "0")?;
            if a != "--message" {
                if let Err(e) = notify(&c) {
                    put(&c, "error", &e.to_string())?;
                    return Err(e);
                }
            }
        }
        _ => bail!("Nieznane polecenie. Użyj nexus --help"),
    }
    Ok(())
}

use anyhow::{Context, Result};
use chrono::{Datelike, Local, NaiveDate, Timelike};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    os::unix::fs::PermissionsExt,
    path::PathBuf,
};
pub mod api;
pub mod demo;
pub const PAGES: [(&str, &str, &str); 12] = [
    ("overview", "Przegląd", "layout-dashboard"),
    ("grades", "Oceny", "graduation-cap"),
    ("schedule", "Plan lekcji", "calendar-days"),
    ("messages", "Wiadomości", "mail"),
    ("calendar", "Terminarz", "calendar-check"),
    ("attendance", "Frekwencja", "list-checks"),
    ("tasks", "Zadania", "notebook-pen"),
    ("stats", "Statystyki", "chart-no-axes-column"),
    ("news", "Ogłoszenia", "megaphone"),
    ("notes", "Uwagi i pochwały", "messages-square"),
    ("history", "Aktywność", "bell"),
    ("settings", "Ustawienia", "settings-2"),
];
pub fn title(k: &str) -> &'static str {
    PAGES
        .iter()
        .find(|p| p.0 == k)
        .map(|p| p.1)
        .unwrap_or("NEXUS")
}
pub fn now() -> i64 {
    Local::now().timestamp()
}
pub fn today() -> NaiveDate {
    Local::now().date_naive()
}
pub fn monday() -> NaiveDate {
    today() - chrono::Duration::days(today().weekday().num_days_from_monday() as i64)
}
pub fn hm() -> String {
    Local::now().format("%H:%M").to_string()
}
pub fn stamp(t: i64) -> String {
    if t <= 0 {
        return "Jeszcze nie synchronizowano".into();
    }
    chrono::DateTime::from_timestamp(t, 0)
        .map(|v| v.with_timezone(&Local).format("%d.%m · %H:%M").to_string())
        .unwrap_or_default()
}
pub fn fmt(x: Option<f64>) -> String {
    x.map(|v| format!("{v:.2}").replace('.', ","))
        .unwrap_or("—".into())
}
pub fn bare(s: &str) -> String {
    s.chars().take(10).collect()
}
pub fn date(s: &str) -> String {
    bare(s)
        .parse::<NaiveDate>()
        .map(|x| x.format("%d.%m").to_string())
        .unwrap_or_default()
}
pub fn day(d: NaiveDate) -> String {
    format!(
        "{} {}",
        [
            "Poniedziałek",
            "Wtorek",
            "Środa",
            "Czwartek",
            "Piątek",
            "Sobota",
            "Niedziela"
        ][d.weekday().num_days_from_monday() as usize],
        d.format("%d.%m")
    )
}
pub fn minute(s: &str) -> i32 {
    chrono::NaiveTime::parse_from_str(s, "%H:%M")
        .map(|x| x.num_seconds_from_midnight() as i32 / 60)
        .unwrap_or(0)
}
pub fn dir(demo: bool) -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").expect("Brak HOME")).join(".local/share")
        })
        .join(if demo { "nexus-demo" } else { "nexus" })
}
pub fn exe(name: &str) -> PathBuf {
    std::env::current_exe().unwrap().with_file_name(name)
}
/// Tasks detached from the parent must not depend on a temporary AppImage mount.
pub fn launcher() -> PathBuf {
    std::env::var_os("NEXUS_APPIMAGE_LAUNCHER")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute() && p.is_file())
        .unwrap_or_else(|| exe("nexus"))
}
pub fn harden() {
    unsafe {
        libc::umask(0o077);
    }
}
pub fn db(demo: bool) -> Result<Connection> {
    let p = dir(demo);
    fs::create_dir_all(&p)?;
    fs::set_permissions(&p, fs::Permissions::from_mode(0o700))?;
    let c = Connection::open(p.join("local.db"))?;
    schema(&c)?;
    if demo && get(&c, "data")?.is_none() {
        demo::seed(&c)?
    }
    Ok(c)
}
fn schema(c: &Connection) -> Result<()> {
    c.busy_timeout(std::time::Duration::from_secs(5))?;
    c.execute_batch("CREATE TABLE IF NOT EXISTS kv(k TEXT PRIMARY KEY,v TEXT NOT NULL);
 CREATE TABLE IF NOT EXISTS events(id INTEGER PRIMARY KEY, ts INTEGER, section TEXT, title TEXT, body TEXT, unread INTEGER DEFAULT 1, pending INTEGER DEFAULT 0);
 CREATE TABLE IF NOT EXISTS baseline(section TEXT PRIMARY KEY);
 CREATE TABLE IF NOT EXISTS reminders(k TEXT PRIMARY KEY);
 CREATE TABLE IF NOT EXISTS trend(day TEXT PRIMARY KEY, value REAL);")?;
    Ok(())
}
/// Izolowana kolejka sprawdzająca ten sam mechanizm dostarczenia co synchronizacja.
pub fn notification_probe() -> Result<Connection> {
    let c = Connection::open_in_memory()?;
    schema(&c)?;
    let mut p = Pref::default();
    p.0.insert("show".into(), "1".into());
    save(&c, "pref", &p)?;
    add(
        &c,
        &p,
        "history",
        "NEXUS · Test powiadomień",
        "To jest lokalny test. Kliknij, aby otworzyć aktywność.",
        "test",
    )?;
    Ok(c)
}
pub fn get(c: &Connection, k: &str) -> Result<Option<String>> {
    Ok(c.query_row("SELECT v FROM kv WHERE k=?", [k], |r| r.get(0))
        .optional()?)
}
pub fn put(c: &Connection, k: &str, v: &str) -> Result<()> {
    c.execute("INSERT INTO kv VALUES(?1,?2) ON CONFLICT(k) DO UPDATE SET v=excluded.v WHERE v<>excluded.v",params![k,v])?;
    Ok(())
}
pub fn read<T: serde::de::DeserializeOwned + Default>(c: &Connection, k: &str) -> Result<T> {
    match get(c, k)? {
        None => Ok(T::default()),
        Some(s) => Ok(serde_json::from_str(&s).context("Uszkodzony zapis lokalny")?),
    }
}
pub fn save<T: Serialize>(c: &Connection, k: &str, v: &T) -> Result<()> {
    put(c, k, &serde_json::to_string(v)?)
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Pref(pub BTreeMap<String, String>);
impl Pref {
    pub fn s(&self, k: &str, d: &str) -> String {
        self.0.get(k).cloned().unwrap_or_else(|| d.into())
    }
    pub fn on(&self, k: &str) -> bool {
        self.s(k, "") == "1"
    }
    pub fn n(&self, k: &str, d: i64) -> i64 {
        self.s(k, "").parse().unwrap_or(d)
    }
    pub fn quiet(&self, h: i64) -> bool {
        let (a, b) = (self.n("from", 22), self.n("to", 7));
        self.on("dnd")
            || self.on("quiet")
                && if a > b {
                    h >= a || h < b
                } else {
                    h >= a && h < b
                }
    }
    pub fn value(&self, s: &str) -> Option<f64> {
        let s = s.trim().to_lowercase().replace('−', "-");
        if let Some(v) = self.0.get(&format!("v:{s}")) {
            if !v.is_empty() {
                return v
                    .replace(',', ".")
                    .parse::<f64>()
                    .ok()
                    .filter(|v| v.is_finite() && (0.0..=6.).contains(v));
            }
        }
        if s == "nb" {
            return Some(0.);
        }
        let n = s.trim_end_matches(['+', '-']).parse::<u8>().ok()?;
        if !(1..=6).contains(&n) {
            return None;
        }
        match s.get(1..)? {
            "" => Some(n as f64),
            "+" if n < 6 => Some(n as f64 + 0.5),
            "-" if n > 1 => Some(n as f64 - 0.25),
            _ => None,
        }
    }
}
#[derive(Clone, Default, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Item {
    pub id: String,
    pub subject: String,
    pub date: String,
    pub name: String,
    pub body: String,
    pub teacher: String,
    pub value: String,
    pub weight: f64,
    pub sem: u8,
    pub replaces: String,
    pub kind: String,
    pub start: String,
    pub end: String,
    pub room: String,
    pub unread: bool,
    pub skip: bool,
}
impl Item {
    pub fn exam(&self) -> bool {
        let s = format!("{} {}", self.name, self.body).to_lowercase();
        [
            "sprawdzian",
            "kartków",
            "test",
            "klasów",
            "praca klasowa",
            "egzamin",
        ]
        .iter()
        .any(|w| s.contains(w))
    }
    pub fn live(&self) -> bool {
        self.kind != "Odwołana"
            && (self.date > today().to_string()
                || self.date == today().to_string() && self.end > hm())
    }
    pub fn label(&self) -> String {
        [self.subject.as_str(), self.name.as_str()]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" · ")
    }
}
#[derive(Default, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Data {
    pub account: String,
    pub name: String,
    pub class: String,
    pub lucky: String,
    pub inbox_count: Option<usize>,
    pub rows: BTreeMap<String, Vec<Item>>,
    pub time: i64,
    pub warnings: Vec<String>,
}
impl Data {
    pub fn list(&self, k: &str) -> &[Item] {
        self.rows.get(k).map(Vec::as_slice).unwrap_or_default()
    }
    pub fn grades(&self) -> &[Item] {
        self.list("grades")
    }
    pub fn subjects(&self) -> BTreeSet<String> {
        ["grades", "schedule", "attendance"]
            .iter()
            .flat_map(|k| self.list(k))
            .map(|r| r.subject.clone())
            .filter(|s| !s.is_empty())
            .collect()
    }
    pub fn next(&self) -> Option<&Item> {
        self.list("schedule").iter().find(|r| r.live())
    }
    pub fn unread(&self) -> usize {
        self.inbox_count
            .unwrap_or_else(|| self.list("messages").iter().filter(|i| i.unread).count())
    }
    pub fn attendance(&self, sub: &str) -> Option<f64> {
        let mut a = 0;
        let mut b = 0;
        for i in self.list("attendance") {
            if (sub.is_empty() || i.subject == sub) && !i.skip {
                a += 1;
                b += i32::from(i.value == "1")
            }
        }
        (a > 0).then(|| 100. * b as f64 / a as f64)
    }
}
#[derive(Default, Debug, Clone, Copy)]
pub struct Mean {
    pub sum: f64,
    pub den: f64,
    pub count: usize,
}
impl Mean {
    pub fn result(self) -> Option<f64> {
        (self.den > 0.).then(|| self.sum / self.den)
    }
    pub fn need(self, target: f64, w: f64) -> f64 {
        (target * (self.den + w) - self.sum) / w
    }
    pub fn fives(self, target: f64, w: f64, five: f64) -> Option<u64> {
        if self.result().is_some_and(|x| x >= target) {
            Some(0)
        } else if self.den == 0. && five >= target {
            Some(1)
        } else if five <= target || w <= 0. {
            None
        } else {
            Some((((target * self.den - self.sum) / (w * (five - target))) - 1e-10).ceil() as u64)
        }
    }
}
pub fn mean(items: &[Item], p: &Pref, sub: &str, sem: u8, weighted: bool, kind: &str) -> Mean {
    let mut m = Mean::default();
    let replaced: BTreeSet<_> = items
        .iter()
        .filter(|g| !g.replaces.is_empty() && g.kind == kind)
        .map(|g| g.replaces.as_str())
        .collect();
    for g in items {
        if g.kind != kind
            || sem != 0 && g.sem != sem
            || !sub.is_empty() && g.subject != sub
            || sub.is_empty() && p.on(&format!("omit:{}", g.subject))
            || !p.on("both") && replaced.contains(g.id.as_str())
            || g.skip && !p.on("ignored") && kind.is_empty()
        {
            continue;
        }
        if let Some(v) = p.value(&g.value) {
            let w = if weighted { g.weight.max(0.) } else { 1. };
            m.sum += v * w;
            m.den += w;
            m.count += 1
        }
    }
    m
}
pub fn overall(gs: &[Item], p: &Pref, sem: u8) -> Option<f64> {
    let names: BTreeSet<_> = gs.iter().map(|g| &g.subject).collect();
    let mut m = Mean::default();
    for n in names {
        if !p.on(&format!("omit:{n}")) {
            if let Some(v) = mean(gs, p, n, sem, !p.on("arithmetic"), "").result() {
                m.den += 1.;
                m.sum += v
            }
        }
    }
    m.result()
}
#[derive(Clone, Debug)]
pub struct Event {
    pub id: i64,
    pub ts: i64,
    pub section: String,
    pub title: String,
    pub body: String,
    pub unread: bool,
}
pub fn events(c: &Connection, pending: bool) -> Result<Vec<Event>> {
    let mut q=c.prepare("SELECT id,ts,section,title,body,unread FROM events WHERE (?1=0 OR pending=1) ORDER BY id DESC")?;
    let rows = q.query_map([pending], |r| {
        Ok(Event {
            id: r.get(0)?,
            ts: r.get(1)?,
            section: r.get(2)?,
            title: r.get(3)?,
            body: r.get(4)?,
            unread: r.get(5)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}
pub fn trend(c: &Connection) -> Result<Vec<(String, f64)>> {
    let mut q = c.prepare("SELECT day,value FROM trend ORDER BY day")?;
    let r = q.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
    Ok(r.collect::<Result<_, _>>()?)
}
pub fn newgrades(c: &Connection) -> usize {
    c.query_row(
        "SELECT count(*) FROM events WHERE section='grades' AND unread=1",
        [],
        |r| r.get(0),
    )
    .unwrap_or_default()
}
fn add(c: &Connection, p: &Pref, k: &str, subject: &str, body: &str, cat: &str) -> Result<()> {
    let pending = !p.quiet(Local::now().hour() as i64)
        && !p.on(&format!("mute:{k}"))
        && !p.on(&format!("mute:{cat}"));
    c.execute(
        "INSERT INTO events(ts,section,title,body,pending) VALUES(?,?,?,?,?)",
        params![now(), k, subject, body, pending],
    )?;
    Ok(())
}
pub fn commit(c: &Connection, old: &Data, d: &Data, updated: &BTreeSet<String>) -> Result<()> {
    let t = c.unchecked_transaction()?;
    let p: Pref = read(&t, "pref")?;
    for k in updated {
        let first = t.execute("INSERT OR IGNORE INTO baseline VALUES(?)", [k])? > 0;
        if first || k == "attendance" {
            continue;
        }
        let prev: BTreeMap<_, _> = old.list(k).iter().map(|r| (&r.id, r)).collect();
        for i in d.list(k) {
            let before = prev.get(&i.id).copied();
            if before == Some(i) {
                continue;
            }
            let (h, b, cat) = match k.as_str() {
                "grades" => {
                    if before.is_some_and(|v| {
                        v.value == i.value
                            && v.name == i.name
                            && v.weight == i.weight
                            && v.replaces == i.replaces
                            && v.skip == i.skip
                            && v.body == i.body
                            && v.sem == i.sem
                            && v.kind == i.kind
                    }) {
                        continue;
                    }
                    let prior = before.or_else(|| prev.get(&i.replaces).copied());
                    let change = if !i.replaces.is_empty() && before.is_none() {
                        "Poprawa"
                    } else if before.is_some() {
                        "Zmiana oceny"
                    } else {
                        "Nowa ocena"
                    };
                    let avg = |data: &Data| {
                        fmt(
                            mean(data.grades(), &p, &i.subject, 0, !p.on("arithmetic"), "")
                                .result(),
                        )
                    };
                    let v = prior.map(|a| format!("{} → ", a.value)).unwrap_or_default();
                    (
                        format!("{change} · {}", i.subject),
                        format!(
                            "{v}{} · {} · waga {}\nŚrednia {} → {}",
                            i.value,
                            i.name,
                            i.weight,
                            avg(old),
                            avg(d)
                        ),
                        change,
                    )
                }
                "schedule" => {
                    if !i.live() && i.kind != "Odwołana"
                        || i.date < today().to_string()
                        || before.is_none() && i.kind.is_empty()
                    {
                        continue;
                    }
                    let kind = if i.kind.is_empty() {
                        "Zmiana planu"
                    } else {
                        &i.kind
                    };
                    (
                        format!("{kind} · {}", i.subject),
                        format!("{} · {} · {} {}", date(&i.date), i.start, i.room, i.teacher),
                        kind,
                    )
                }
                "messages" if before.is_none() => (
                    format!("Wiadomość · {}", i.teacher),
                    i.name.clone(),
                    "messages",
                ),
                "news" | "tasks" | "notes" | "calendar"
                    if before.is_none()
                        || before.is_some_and(|v| {
                            v.date != i.date || v.body != i.body || v.name != i.name
                        }) =>
                {
                    (
                        format!("{} · {}", title(k), i.label()),
                        format!("{} {}", date(&i.date), i.body),
                        "wpis",
                    )
                }
                _ => continue,
            };
            add(&t, &p, k, &h, &b, cat)?
        }
        if k == "grades" {
            for i in old.grades() {
                if !d
                    .grades()
                    .iter()
                    .any(|r| r.id == i.id || r.replaces == i.id)
                {
                    add(
                        &t,
                        &p,
                        k,
                        &format!("Usunięto ocenę · {}", i.subject),
                        &format!("{} · {}", i.value, i.name),
                        "Zmiana oceny",
                    )?
                }
            }
        }
    }
    if old.time != 0 && updated.contains("calendar") {
        for i in d.list("calendar") {
            let delta = i
                .date
                .parse::<NaiveDate>()
                .map(|x| (x - today()).num_days())
                .unwrap_or(-1);
            if old
                .list("calendar")
                .iter()
                .any(|e| e.id == i.id && e.date == i.date)
                && i.exam()
                && (0..=p.n("remind", 1)).contains(&delta)
                && t.execute(
                    "INSERT OR IGNORE INTO reminders VALUES(?)",
                    [format!("{}:{}", i.id, i.date)],
                )? > 0
            {
                add(
                    &t,
                    &p,
                    "calendar",
                    &format!("Przypomnienie · {}", i.label()),
                    &format!("{} · {}", date(&i.date), i.body),
                    "alarm",
                )?
            }
        }
    }
    if let Some(x) = overall(d.grades(), &p, 0) {
        t.execute("INSERT INTO trend VALUES(?,?) ON CONFLICT(day) DO UPDATE SET value=excluded.value WHERE value<>excluded.value",params![today().to_string(),x])?;
    }
    save(&t, "data", d)?;
    put(&t, "error", "")?;
    put(&t, "fail", "0")?;
    put(&t, "retry", "0")?;
    t.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests;

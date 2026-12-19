//! Nieoficjalny klient tylko do odczytu. Źródła formatu odpowiedzi w README.
use super::*;
use anyhow::{bail, ensure};
use base64::{engine::general_purpose::STANDARD, Engine};
use reqwest::{
    cookie::{CookieStore, Jar},
    Client, RequestBuilder, Url,
};
use serde_json::Value as V;
use std::{
    io::Write,
    process::{Command, Stdio},
    sync::Arc,
    time::Duration,
};
const S: &str = "https://synergia.librus.pl";
const A: &str = "https://api.librus.pl/OAuth/Authorization?client_id=46";
const M: &str = "https://wiadomosci.librus.pl/api/inbox/messages";
const AUTH: &str = "Wymagane logowanie";
const KEY: &str = "Odblokuj magazyn Secret Service lub zainstaluj secret-tool.";
#[derive(Default, Serialize, Deserialize)]
struct Session {
    cookies: BTreeMap<String, String>,
    time: i64,
    credentials: Option<(String, String)>,
}
fn key(op: &str) -> Command {
    let mut c = Command::new("secret-tool");
    c.arg(op);
    if op == "store" {
        c.arg("--label=NEXUS · Synergia");
    }
    c.args(["application", "pl.nexus.synergia", "profile", "default"])
        .stderr(Stdio::null());
    c
}
pub fn forget() -> Result<()> {
    let status = key("clear").status().context(KEY)?;
    ensure!(
        status.success(),
        "Nie udało się potwierdzić usunięcia sesji w Secret Service."
    );
    Ok(())
}
fn load() -> Result<Session> {
    let out = key("lookup").output().context(KEY)?;
    ensure!(
        out.status.success(),
        "Brak sesji. Zaloguj się lub odblokuj Secret Service."
    );
    serde_json::from_slice(&out.stdout).map_err(|_| anyhow::anyhow!(KEY))
}
fn store(s: &Session) -> Result<()> {
    let mut proc = key("store")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .context(KEY)?;
    proc.stdin
        .take()
        .unwrap()
        .write_all(&serde_json::to_vec(s)?)
        .context(KEY)?;
    ensure!(proc.wait()?.success(), KEY);
    Ok(())
}
fn allowed(u: &Url) -> bool {
    u.scheme() == "https"
        && u.port_or_known_default() == Some(443)
        && u.username().is_empty()
        && u.password().is_none()
        && matches!(
            u.host_str(),
            Some("api.librus.pl" | "synergia.librus.pl" | "wiadomosci.librus.pl")
        )
}
struct Portal {
    http: Client,
    jar: Arc<Jar>,
}
fn net(_: reqwest::Error) -> anyhow::Error {
    anyhow::anyhow!("Brak połączenia z Librusem. Sprawdź sieć i certyfikaty.")
}
fn challenge(t: &str) -> Result<()> {
    let s = t.to_lowercase();
    ensure!(
        ![
            "g-recaptcha",
            "captcha_required",
            "captcha-required",
            "hcaptcha",
            "wymagana weryfikacja"
        ]
        .iter()
        .any(|m| s.contains(m)),
        "Librus wymaga weryfikacji. Otwórz portal w przeglądarce."
    );
    Ok(())
}
impl Portal {
    fn new(s: &Session) -> Result<Self> {
        let jar = Arc::new(Jar::default());
        for (url, cookies) in &s.cookies {
            let u = Url::parse(url)?;
            if allowed(&u) {
                for pair in cookies.split("; ") {
                    jar.add_cookie_str(&format!("{pair}; Path=/; Secure"), &u)
                }
            }
        }
        let http = Client::builder()
            .user_agent("NEXUS/0.1.1 (Linux x86_64)")
            .cookie_provider(jar.clone())
            .https_only(true)
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(8))
            .timeout(Duration::from_secs(24))
            .build()
            .map_err(net)?;
        Ok(Self { http, jar })
    }
    fn snapshot(&self, s: &mut Session) {
        s.cookies.clear();
        for url in [S, "https://api.librus.pl", "https://wiadomosci.librus.pl"] {
            if let Some(h) = self.jar.cookies(&Url::parse(url).unwrap()) {
                if let Ok(v) = h.to_str() {
                    s.cookies.insert(url.into(), v.into());
                }
            }
        }
    }
    async fn send(&self, r: RequestBuilder) -> Result<reqwest::Response> {
        let response = r.send().await.map_err(net)?;
        let status = response.status().as_u16();
        if status == 429 || status == 503 {
            let n = response
                .headers()
                .get("retry-after")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(900)
                .clamp(60, 86400);
            bail!("Limit lub przerwa w Librusie · {n}")
        }
        if matches!(status, 401 | 403) {
            bail!(AUTH)
        }
        ensure!(status < 400, "Błąd Librusa HTTP {status}");
        Ok(response)
    }
    async fn follow(&self, mut u: Url) -> Result<String> {
        for _ in 0..10 {
            ensure!(allowed(&u), "Nieobsługiwane przekierowanie logowania");
            let r = self.send(self.http.get(u.clone())).await?;
            if let Some(loc) = r.headers().get("location") {
                u = u.join(loc.to_str()?)?
            } else {
                let t = r.text().await.map_err(net)?;
                challenge(&t)?;
                return Ok(t);
            }
        }
        bail!("Zbyt wiele przekierowań")
    }
    async fn login(&self, user: &str, password: &str) -> Result<()> {
        let r = self
            .send(self.http.get(format!("{S}/loguj/portalRodzina")))
            .await?;
        let next = r.url().join(
            r.headers()
                .get("location")
                .context("Portal nie rozpoczął logowania")?
                .to_str()?,
        )?;
        ensure!(
            allowed(&next) && next.host_str() == Some("api.librus.pl"),
            "Nieobsługiwany portal logowania"
        );
        let _ = self.send(self.http.get(next)).await?;
        let t = self
            .send(
                self.http
                    .post(A)
                    .header("Origin", "https://api.librus.pl")
                    .header("Referer", A)
                    .header("X-Requested-With", "XMLHttpRequest")
                    .form(&[("action", "login"), ("login", user), ("pass", password)]),
            )
            .await?
            .text()
            .await
            .map_err(net)?;
        challenge(&t)?;
        let v: V = serde_json::from_str(t.trim_start_matches('\u{feff}'))
            .context("Nieobsługiwana odpowiedź logowania")?;
        let go = v["goTo"]
            .as_str()
            .context("Logowanie odrzucone. Sprawdź konto Synergii i wymaganą weryfikację.")?;
        self.follow(Url::parse(A)?.join(go)?).await?;
        let cookies = self.jar.cookies(&Url::parse(S)?);
        ensure!(
            cookies.is_some_and(|s| s.to_str().unwrap_or("").contains("oauth_token=")),
            "Nie ukończono logowania. Sprawdź weryfikację w portalu."
        );
        Ok(())
    }
    async fn json(&self, url: &str) -> Result<V> {
        let r = self
            .send(self.http.get(url).header("Accept", "application/json"))
            .await?;
        ensure!(r.status().is_success(), AUTH);
        let text = r.text().await.map_err(net)?;
        if text.trim_start().starts_with('<') {
            challenge(&text)?;
            bail!(AUTH)
        }
        serde_json::from_str(text.trim_start_matches('\u{feff}'))
            .context("Nieznany format danych Librusa")
    }
    async fn data(&self, path: &str) -> Result<V> {
        self.json(&format!("{S}/gateway/api/2.0/{path}")).await
    }
}
type Raw = BTreeMap<String, V>;
fn strv(v: &V) -> String {
    match v {
        V::String(s) => s.trim().into(),
        V::Number(n) => n.to_string(),
        _ => String::new(),
    }
}
fn id(v: &V) -> String {
    strv(v.get("Id").unwrap_or(v))
}
fn yes(v: &V) -> bool {
    v.as_bool().unwrap_or_else(|| strv(v) == "1")
}
fn arr(v: &V) -> &[V] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}
fn person(v: &V) -> String {
    format!("{} {}", strv(&v["FirstName"]), strv(&v["LastName"]))
        .trim()
        .into()
}
fn decode(s: &str) -> String {
    let Ok(bytes) = STANDARD.decode(s) else {
        return s.into();
    };
    let v = String::from_utf8_lossy(&bytes);
    v.split_once("<![CDATA[")
        .map(|(_, x)| x.split("]]>").next().unwrap_or(x))
        .unwrap_or(&v)
        .trim()
        .to_string()
}
fn clock(v: &V) -> String {
    strv(v).chars().take(5).collect()
}
fn parse(raw: &Raw, old: &Data, fresh: &BTreeSet<String>) -> Result<(Data, BTreeSet<String>)> {
    let mut d = old.clone();
    d.time = now();
    d.warnings.clear();
    let get = |k: &str| raw.get(k).unwrap_or(&V::Null);
    let me = &get("Me")["Me"];
    let who = id(&me["User"]);
    let acct = id(&me["Account"]);
    ensure!(
        !who.is_empty() || !acct.is_empty(),
        "Nie udało się ustalić konta"
    );
    d.account = format!("{acct}/{who}");
    ensure!(
        old.account.is_empty() || old.account == d.account,
        "Inne konto. Najpierw usuń lokalne dane poprzedniego profilu."
    );
    d.name = person(&me["User"]);
    if d.name.is_empty() {
        d.name = "Uczeń".into()
    }
    let cl = &get("Classes")["Class"];
    d.class = format!("{}{}", strv(&cl["Number"]), strv(&cl["Symbol"]));
    let lucky = &get("LuckyNumbers")["LuckyNumber"];
    d.lucky = if bare(&strv(&lucky["LuckyNumberDay"])) == today().to_string() {
        strv(&lucky["LuckyNumber"])
    } else {
        String::new()
    };
    let mut maps = BTreeMap::new();
    for (k, key) in [
        ("Subjects", "Subjects"),
        ("Users", "Users"),
        ("Classrooms", "Classrooms"),
        ("Grades/Categories", "Categories"),
        ("Grades/Comments", "Comments"),
        ("HomeWorks/Categories", "Categories"),
        ("Attendances/Types", "Types"),
        ("Lessons", "Lessons"),
    ] {
        for v in arr(&get(k)[key]) {
            maps.insert((k, id(v)), v);
        }
    }
    let lookup = |k: &str, v: &V| maps.get(&(k, id(v))).copied().unwrap_or(&V::Null);
    let label = |k: &str, v: &V| {
        let a = lookup(k, v);
        let n = strv(&a["Name"]);
        if !n.is_empty() {
            n
        } else if k == "Users" {
            person(a)
        } else if k == "Subjects" && !id(v).is_empty() {
            format!("Przedmiot {}", id(v))
        } else {
            strv(&v["Name"])
        }
    };
    let mut updated = BTreeSet::new();
    for (page, path, key) in [
        ("grades", "Grades", "Grades"),
        ("attendance", "Attendances", "Attendances"),
        ("messages", "Inbox", "data"),
        ("news", "SchoolNotices", "SchoolNotices"),
        ("notes", "Notes", "Notes"),
        ("calendar", "HomeWorks", "HomeWorks"),
        ("tasks", "HomeWorkAssignments", "HomeWorkAssignments"),
    ] {
        if !fresh.contains(path) || !get(path)[key].is_array() {
            d.warnings.push(title(page).into());
            continue;
        }
        let mut list = Vec::new();
        for v in arr(&get(path)[key]) {
            let mut r = Item {
                id: id(v),
                date: strv(&v["Date"]),
                subject: label("Subjects", &v["Subject"]),
                teacher: label("Users", &v["Teacher"]),
                ..Default::default()
            };
            match page {
                "grades" => {
                    let cat = lookup("Grades/Categories", &v["Category"]);
                    r.value = strv(&v["Grade"]);
                    r.sem = strv(&v["Semester"]).parse().unwrap_or_default();
                    r.name = strv(&cat["Name"]);
                    r.weight = strv(&cat["Weight"])
                        .replace(',', ".")
                        .parse::<f64>()
                        .ok()
                        .filter(|x| x.is_finite() && *x >= 0.)
                        .unwrap_or(1.);
                    r.skip =
                        cat["CountToTheAverage"] == false && !r.value.eq_ignore_ascii_case("nb");
                    r.date = strv(&v["AddDate"]);
                    r.replaces = id(&v["Improvement"]);
                    r.teacher = label("Users", &v["AddedBy"]);
                    r.body = arr(&v["Comments"])
                        .iter()
                        .map(|x| strv(&lookup("Grades/Comments", x)["Text"]))
                        .collect::<Vec<_>>()
                        .join("\n");
                    r.kind = if yes(&v["IsFinalProposition"]) || yes(&v["IsSemesterProposition"]) {
                        "Przewidywana"
                    } else if yes(&v["IsFinal"]) {
                        "Końcowa"
                    } else if yes(&v["IsSemester"]) {
                        "Semestralna"
                    } else {
                        ""
                    }
                    .into();
                }
                "attendance" => {
                    let t = lookup("Attendances/Types", &v["Type"]);
                    r.name = strv(&t["Name"]);
                    r.skip = t["IsPresenceKind"].is_null();
                    r.value = if yes(&t["IsPresenceKind"]) { "1" } else { "0" }.into();
                    r.subject = label("Subjects", &lookup("Lessons", &v["Lesson"])["Subject"]);
                }
                "messages" => {
                    r.id = strv(&v["messageId"]);
                    r.name = strv(&v["topic"]);
                    r.teacher = strv(&v["senderName"]);
                    if r.teacher.is_empty() {
                        r.teacher = format!(
                            "{} {}",
                            strv(&v["senderFirstName"]),
                            strv(&v["senderLastName"])
                        )
                    }
                    r.date = strv(&v["sendDate"]);
                    r.unread = strv(&v["readDate"]).is_empty();
                    r.body = decode(&strv(&v["content"]));
                }
                "news" => {
                    r.name = strv(&v["Subject"]);
                    r.date = strv(&v["CreationDate"]);
                    r.body = strv(&v["Content"]);
                }
                "notes" => {
                    r.name = if yes(&v["Positive"]) {
                        "Pochwała"
                    } else {
                        "Uwaga"
                    }
                    .into();
                    r.body = strv(&v["Text"]);
                }
                "calendar" => {
                    r.name = label("HomeWorks/Categories", &v["Category"]);
                    r.body = strv(&v["Content"]);
                    r.start = clock(&v["TimeFrom"]);
                    r.date = bare(&r.date);
                }
                "tasks" => {
                    r.date = bare(&strv(&v["DueDate"]));
                    r.name = strv(&v["Topic"]);
                    r.body = strv(&v["Text"]);
                    r.subject = label("Subjects", &lookup("Lessons", &v["Lesson"])["Subject"]);
                }
                _ => (),
            }
            if !r.id.is_empty() {
                list.push(r)
            }
        }
        if list.len() != arr(&get(path)[key]).len() {
            d.warnings.push(title(page).into());
            continue;
        }
        list.sort_by(|a, b| (&a.date, &a.id).cmp(&(&b.date, &b.id)));
        if !matches!(page, "tasks" | "calendar") {
            list.reverse()
        }
        updated.insert(page.into());
        d.rows.insert(page.into(), list);
    }
    let mut plan = Vec::new();
    for n in 0..2 {
        let week = format!(
            "Timetables?weekStart={}",
            monday() + chrono::Duration::days(n * 7)
        );
        if !fresh.contains(&week) {
            d.warnings.push(format!("Plan tyg. {}", n + 1))
        }
        if let Some(days) = get(&week)["Timetable"].as_object() {
            for (date, slots) in days {
                for (slot, blocks) in arr(slots).iter().enumerate() {
                    for (j, v) in arr(blocks).iter().enumerate() {
                        let mut name = strv(&v["LessonNo"]);
                        if name.is_empty() {
                            name = slot.to_string()
                        }
                        plan.push(Item {
                            id: format!("{date}/{slot}/{j}"),
                            date: date.clone(),
                            subject: label("Subjects", &v["Subject"]),
                            teacher: label("Users", &v["Teacher"]),
                            room: label("Classrooms", &v["Classroom"]),
                            name,
                            start: clock(&v["HourFrom"]),
                            end: clock(&v["HourTo"]),
                            body: strv(&v["SubstitutionNote"]),
                            kind: if yes(&v["IsCanceled"]) {
                                "Odwołana"
                            } else if yes(&v["IsSubstitutionClass"]) {
                                "Zastępstwo"
                            } else {
                                ""
                            }
                            .into(),
                            ..Default::default()
                        })
                    }
                }
            }
        }
    }
    if fresh.iter().any(|v| v.starts_with("Timetables?")) {
        plan.sort_by(|a, b| (&a.date, &a.start).cmp(&(&b.date, &b.start)));
        d.rows.insert("schedule".into(), plan);
        updated.insert("schedule".into());
    }
    ensure!(
        !updated.is_empty(),
        "Brak dostępnych sekcji. Zachowano poprzednie dane."
    );
    Ok((d, updated))
}
fn stop(e: &anyhow::Error) -> bool {
    let s = e.to_string();
    s.starts_with("Limit") || s.contains("weryfikacji") || s.starts_with("Brak połączenia")
}
pub async fn sync(
    c: &Connection,
    login: Option<(String, String, bool)>,
    message: Option<&str>,
) -> Result<()> {
    let old: Data = read(c, "data")?;
    let explicit_login = login.is_some();
    let mut s = if login.is_some() {
        Session::default()
    } else {
        load()?
    };
    let portal = Portal::new(&s)?;
    if let Some((u, p, remember)) = login {
        portal.login(&u, &p).await?;
        s.time = now();
        if remember {
            s.credentials = Some((u, p))
        }
    } else if now() - s.time > 7200 {
        match portal
            .send(portal.http.get(format!("{S}/refreshToken")))
            .await
        {
            Ok(r) if r.cookies().any(|x| x.name() == "oauth_token") => s.time = now(),
            Err(e) if stop(&e) => return Err(e),
            _ => (),
        }
    }
    let me = match portal.data("Me").await {
        Err(e) if !explicit_login && e.to_string() == AUTH => {
            let Some((u, p)) = &s.credentials else {
                return Err(e);
            };
            portal.login(u, p).await?;
            s.time = now();
            portal.data("Me").await?
        }
        res => res?,
    };
    let identity = format!("{}/{}", id(&me["Me"]["Account"]), id(&me["Me"]["User"]));
    ensure!(
        identity != "/" && (old.account.is_empty() || identity == old.account),
        "Nie rozpoznano profilu lub zmieniono konto. Sprawdź dane logowania."
    );
    if let Some(mid) = message {
        ensure!(
            old.list("messages").iter().any(|i| i.id == mid)
                && !mid.is_empty()
                && mid
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'),
            "Nieznana wiadomość"
        );
        portal
            .follow(Url::parse(&format!("{S}/wiadomosci3"))?)
            .await?;
        let v = portal.json(&format!("{M}/{mid}")).await?;
        let body = decode(
            v["data"]["Message"]
                .as_str()
                .context("Brak treści wiadomości")?,
        );
        portal.snapshot(&mut s);
        store(&s)?;
        put(c, &format!("msg:{mid}"), &body)?;
        let mut data = old;
        if let Some(i) = data
            .rows
            .get_mut("messages")
            .and_then(|v| v.iter_mut().find(|r| r.id == mid))
        {
            if i.unread {
                data.inbox_count = data.inbox_count.map(|v| v.saturating_sub(1));
            }
            i.unread = false
        }
        save(c, "data", &data)?;
        return Ok(());
    }
    let mut raw: Raw = read(c, "lookup")?;
    let mut fresh = BTreeSet::new();
    raw.retain(|p, _| {
        !p.starts_with("Timetables?")
            || [0, 7]
                .iter()
                .any(|n| p.ends_with(&(monday() + chrono::Duration::days(*n)).to_string()))
    });
    raw.insert("Me".into(), me);
    let refresh = now() - read::<i64>(c, "lookup_time")? > 21600;
    let mut missing = Vec::new();
    for k in [
        "Subjects",
        "Grades/Categories",
        "Users",
        "Classes",
        "Attendances/Types",
        "Lessons",
        "Classrooms",
        "HomeWorks/Categories",
    ] {
        if !refresh && raw.contains_key(k) {
            continue;
        }
        match portal.data(k).await {
            Ok(v) if v.is_object() => {
                raw.insert(k.into(), v);
            }
            Err(e) if stop(&e) => return Err(e),
            _ => missing.push(k.to_owned()),
        }
    }
    let mut payload = raw.clone();
    let mut paths: Vec<_> = [
        "Grades",
        "Grades/Comments",
        "Attendances",
        "Notes",
        "HomeWorks",
        "SchoolNotices",
        "HomeWorkAssignments",
        "LuckyNumbers",
    ]
    .iter()
    .map(|x| x.to_string())
    .collect();
    for n in [0, 7] {
        paths.push(format!(
            "Timetables?weekStart={}",
            monday() + chrono::Duration::days(n)
        ))
    }
    for k in paths {
        if k == "Grades/Comments"
            && !payload.get("Grades").is_some_and(|g| {
                arr(&g["Grades"])
                    .iter()
                    .any(|v| !arr(&v["Comments"]).is_empty())
            })
        {
            continue;
        }
        match portal.data(&k).await {
            Ok(v)
                if v.is_object()
                    && (!k.starts_with("Timetables?") || v["Timetable"].is_object()) =>
            {
                if k.starts_with("Timetables?") {
                    raw.insert(k.clone(), v.clone());
                }
                fresh.insert(k.clone());
                payload.insert(k, v);
            }
            Err(e) if stop(&e) => return Err(e),
            _ => {
                if k == "Grades/Comments" {
                    missing.push("Komentarze".into())
                }
            }
        }
    }
    let mut inbox = portal.json(&format!("{M}?limit=50")).await;
    if inbox.as_ref().is_err_and(|e| !stop(e)) {
        inbox = match portal
            .follow(Url::parse(&format!("{S}/wiadomosci3"))?)
            .await
        {
            Ok(v) if !v.contains("Brak dostępu") => portal.json(&format!("{M}?limit=50")).await,
            Err(e) if stop(&e) => return Err(e),
            _ => inbox,
        }
    }
    match inbox {
        Ok(v) => {
            payload.insert("Inbox".into(), v);
            fresh.insert("Inbox".into());
        }
        Err(e) if stop(&e) => return Err(e),
        _ => (),
    }
    let (mut d, updated) = parse(&payload, &old, &fresh)?;
    if updated.contains("messages") {
        d.inbox_count = None;
        if d.list("messages").len() >= 50 {
            match portal
                .json("https://wiadomosci.librus.pl/api/inbox/unreadMessagesCount")
                .await
            {
                Ok(v) => d.inbox_count = strv(&v["data"]["inbox"]).parse().ok(),
                Err(e) if stop(&e) => return Err(e),
                _ => (),
            }
        }
    }
    if missing.iter().any(|k| k == "Komentarze") {
        if let Some(rows) = d.rows.get_mut("grades") {
            for row in rows {
                if let Some(prior) = old.grades().iter().find(|x| x.id == row.id) {
                    row.body.clone_from(&prior.body);
                }
            }
        }
    }
    if missing.is_empty() && refresh {
        save(c, "lookup_time", &now())?
    }
    d.warnings.extend(missing);
    portal.snapshot(&mut s);
    store(&s)?;
    put(c, "key_saved", "1")?;
    save(c, "lookup", &raw)?;
    commit(c, &old, &d, &updated)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn redirects() {
        for u in [
            "http://api.librus.pl",
            "https://synergia.librus.pl.example.org",
            "https://example.org",
        ] {
            assert!(!allowed(&Url::parse(u).unwrap()))
        }
        assert!(allowed(&Url::parse(A).unwrap()))
    }
    #[test]
    fn captcha_and_content() {
        assert!(challenge("g-recaptcha").is_err());
        assert!(challenge("OK").is_ok());
        let b = STANDARD.encode("<Message><Content><![CDATA[Zażółć]]></Content></Message>");
        assert_eq!(decode(&b), "Zażółć");
    }
    #[test]
    fn different_account_is_rejected() {
        let raw: Raw = serde_json::from_value(
            serde_json::json!({"Me":{"Me":{"User":{"Id":"8"}}},"Grades":{"Grades":[]}}),
        )
        .unwrap();
        let old = Data {
            account: "/7".into(),
            ..Default::default()
        };
        assert!(parse(&raw, &old, &raw.keys().cloned().collect()).is_err())
    }
    #[test]
    fn partial_response_preserves_grade_cache() {
        let raw:Raw=serde_json::from_value(serde_json::json!({"Me":{"Me":{"User":{"Id":"7"}}},"Grades":{"Grades":null},"Notes":{"Notes":[]}})).unwrap();
        let mut old = Data {
            account: "/7".into(),
            ..Default::default()
        };
        old.rows.insert(
            "grades".into(),
            vec![Item {
                value: "5".into(),
                ..Default::default()
            }],
        );
        let (data, new) = parse(&raw, &old, &raw.keys().cloned().collect()).unwrap();
        assert_eq!(data.grades(), old.grades());
        assert!(!new.contains("grades"))
    }
    #[test]
    fn data_shapes() {
        let v = serde_json::json!({"Me":{"Me":{"User":{"Id":5,"FirstName":"Jan"}}},"Subjects":{"Subjects":[{"Id":2,"Name":"Fizyka"}]},"Grades":{"Grades":[{"Id":4,"Grade":"5","Improvement":{"Id":1},"Subject":{"Id":2},"Category":{"Id":1}}]},"Grades/Categories":{"Categories":[{"Id":1,"Weight":"3"}]},"Inbox":{"data":[{"messageId":"m","content":"VGVzdA=="}]}});
        let mut r: Raw = serde_json::from_value(v).unwrap();
        r.insert(format!("Timetables?weekStart={}",monday()),serde_json::json!({"Timetable":{"2026-09-10":[[{"Subject":{"Id":"2"},"IsCanceled":true}]]}}));
        let (d, _) = parse(&r, &Data::default(), &r.keys().cloned().collect()).unwrap();
        assert_eq!(d.grades()[0].weight, 3.);
        assert_eq!(d.grades()[0].replaces, "1");
        assert_eq!(d.list("schedule")[0].subject, "Fizyka");
        assert_eq!(d.list("schedule")[0].kind, "Odwołana");
        assert_eq!(d.list("messages")[0].body, "Test");
    }
}

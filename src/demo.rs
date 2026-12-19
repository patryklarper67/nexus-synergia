use super::*;
pub fn seed(c: &Connection) -> Result<()> {
    let mut d = Data {
        account: "demo".into(),
        name: "Olek Nowak".into(),
        class: "2 TI · DEMO".into(),
        time: now(),
        lucky: "17".into(),
        ..Default::default()
    };
    let names = [
        "Matematyka",
        "Język angielski",
        "Informatyka",
        "Fizyka",
        "Język polski",
        "Geografia",
    ];
    let teachers = [
        "Anna Wolska",
        "Jan Mazur",
        "Piotr Kowal",
        "Ewa Maj",
        "Monika Lis",
        "Olga Krawiec",
    ];
    let mut p = Pref::default();
    for (i, s) in names.iter().enumerate() {
        if i < 4 {
            p.0.insert(format!("fav:{s}"), "1".into());
        }
        for (j, v) in [
            ["5", "4+", "3", "4", "5-"],
            ["5-", "5", "5+", "5", "4"],
            ["6", "5", "5-", "6", "4+"],
            ["4", "4", "2", "5", "3+"],
            ["3", "4", "4-", "4", "4+"],
            ["5", "3+", "4", "5", "4+"],
        ][i]
            .iter()
            .enumerate()
        {
            let r = Item {
                id: format!("{i}-{j}"),
                subject: s.to_string(),
                sem: 1,
                date: (today() - chrono::Duration::days((i + j * 6) as i64)).to_string(),
                teacher: teachers[i].into(),
                name: [
                    "Sprawdzian",
                    "Kartkówka",
                    "Odpowiedź",
                    "Projekt",
                    "Praca na lekcji",
                ][j]
                    .into(),
                value: v.to_string(),
                weight: [3., 2., 1., 2., 1.][j],
                ..Default::default()
            };
            d.rows.entry("grades".into()).or_default().push(r);
        }
        for j in 0..22 {
            let v = (i + j) % 13 != 0;
            d.rows.entry("attendance".into()).or_default().push(Item {
                id: format!("{i}/{j}"),
                subject: s.to_string(),
                date: (today() - chrono::Duration::days(j as i64)).to_string(),
                name: if v { "Obecność" } else { "Nieobecność" }.into(),
                value: if v { "1" } else { "0" }.into(),
                ..Default::default()
            })
        }
    }
    d.rows
        .get_mut("grades")
        .unwrap()
        .sort_by(|a, b| b.date.cmp(&a.date));
    for j in 0..8 {
        for i in 0..6 {
            let m = (i + j) % 6;
            d.rows.entry("schedule".into()).or_default().push(Item {
                id: format!("{j}/{i}"),
                date: (today() + chrono::Duration::days(j as i64)).to_string(),
                name: (i + 1).to_string(),
                subject: names[m].into(),
                teacher: teachers[m].into(),
                room: ["204", "12", "103", "15", "32", "101"][m].into(),
                start: format!("{:02}:00", 8 + i),
                end: format!("{:02}:45", 8 + i),
                kind: if i == 3 { "Zastępstwo" } else { "" }.into(),
                body: if m == 0 { "Funkcja kwadratowa" } else { "" }.into(),
                ..Default::default()
            })
        }
    }
    for (i, (k, n, b)) in [
        (
            "messages",
            "Wycieczka klasowa",
            "Proszę przynieść zgody na wyjazd do piątku.",
        ),
        (
            "messages",
            "Materiały do lekcji",
            "Powtórzcie słownictwo z rozdziału 4.",
        ),
        ("calendar", "Sprawdzian", "Sieci lokalne"),
        ("calendar", "Kartkówka", "Dynamika"),
        ("tasks", "Esej", "Zapisz argumenty do rozprawki."),
        ("news", "Dzień otwarty", "Spotkanie w auli szkoły."),
        ("notes", "Pochwała", "Pomoc w organizacji konkursu."),
    ]
    .iter()
    .enumerate()
    {
        d.rows.entry(k.to_string()).or_default().push(Item {
            id: i.to_string(),
            subject: if *k != "messages" {
                names[i % 6].into()
            } else {
                "".into()
            },
            name: n.to_string(),
            date: (today()
                + chrono::Duration::days(if matches!(*k, "calendar" | "tasks") {
                    i as i64
                } else {
                    0
                }))
            .to_string(),
            teacher: teachers[i % 6].into(),
            body: b.to_string(),
            unread: true,
            ..Default::default()
        });
    }
    save(c, "data", &d)?;
    save(c, "pref", &p)?;
    for (i, (k, h, b)) in [
        ("grades", "Matematyka", "5 · Sprawdzian · waga 3"),
        ("messages", "Anna Wolska", "Wycieczka klasowa"),
        ("schedule", "Fizyka", "Zastępstwo · sala 15"),
        ("grades", "Język angielski", "5− · Odpowiedź ustna"),
        ("calendar", "Informatyka", "Sprawdzian · Sieci lokalne"),
        ("news", "Sekretariat", "Dzień otwarty szkoły"),
        ("notes", "Anna Wolska", "Nowa pochwała"),
    ]
    .iter()
    .enumerate()
    .rev()
    {
        c.execute(
            "INSERT INTO events(ts,section,title,body,unread) VALUES(?,?,?,?,?)",
            params![now() - 300 - i as i64 * 2340, k, h, b, i < 4],
        )?;
    }
    let a = overall(d.grades(), &p, 0).unwrap();
    for (j, delta) in [
        0., -0.09, -0.05, -0.2, -0.14, -0.19, -0.1, -0.22, -0.33, -0.19, -0.28, -0.35,
    ]
    .iter()
    .enumerate()
    {
        c.execute(
            "INSERT OR REPLACE INTO trend VALUES(?,?)",
            params![
                (today() - chrono::Duration::days(j as i64)).to_string(),
                a + delta
            ],
        )?;
    }
    Ok(())
}

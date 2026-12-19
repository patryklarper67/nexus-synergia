use super::*;
fn grade(key: &str, val: &str, w: f64) -> Item {
    Item {
        id: key.into(),
        value: val.into(),
        weight: w,
        subject: "Fizyka".into(),
        sem: 1,
        ..Default::default()
    }
}
fn avg(g: &[Item], pref: &Pref) -> Option<f64> {
    mean(g, pref, "", 0, true, "").result()
}
fn cache() -> Connection {
    let c = Connection::open_in_memory().unwrap();
    schema(&c).unwrap();
    c
}
fn incoming(c: &Connection, k: &str, items: Vec<Item>) {
    let old: Data = read(c, "data").unwrap();
    let mut d = old.clone();
    d.time = now();
    d.rows.insert(k.into(), items);
    commit(c, &old, &d, &[k.into()].into()).unwrap()
}
#[test]
fn polish_scale() {
    let p = Pref::default();
    for (s, v) in [
        ("1", 1.),
        ("1+", 1.5),
        ("2-", 1.75),
        ("3+", 3.5),
        ("4−", 3.75),
        ("4+", 4.5),
        ("5+", 5.5),
        ("6-", 5.75),
        ("6", 6.),
        ("Nb", 0.),
    ] {
        assert_eq!(p.value(s), Some(v))
    }
    assert_eq!(p.value("np"), None);
    assert_eq!(p.value("6+"), None)
}
#[test]
fn no_data_is_not_zero() {
    assert_eq!(avg(&[], &Pref::default()), None);
    assert_eq!(avg(&[grade("a", "4", 0.)], &Pref::default()), None)
}
#[test]
fn weighted_and_arithmetic() {
    let p = Pref::default();
    let g = [grade("1", "3", 1.), grade("2", "5", 3.)];
    assert_eq!(avg(&g, &p), Some(4.5));
    assert_eq!(mean(&g, &p, "", 0, false, "").result(), Some(4.))
}
#[test]
fn replacement_chain() {
    let mut p = Pref::default();
    let g = grade("a", "nb", 1.);
    assert_eq!(avg(std::slice::from_ref(&g), &p), Some(0.));
    let mut h = grade("b", "2", 1.);
    h.replaces = "a".into();
    let mut i = grade("c", "5", 1.);
    i.replaces = "b".into();
    let gs = [g, h, i];
    assert_eq!(avg(&gs, &p), Some(5.));
    p.0.insert("both".into(), "1".into());
    assert_eq!(avg(&gs, &p), Some(7. / 3.))
}
#[test]
fn nb_to_six() {
    let a = grade("a", "nb", 2.);
    let mut b = grade("b", "6", 1.);
    b.replaces = "a".into();
    assert_eq!(avg(&[a, b], &Pref::default()), Some(6.))
}
#[test]
fn subjects_and_semesters() {
    let mut p = Pref::default();
    let mut c = grade("c", "6", 1.);
    c.subject = "Polski".into();
    c.sem = 2;
    let mut f = grade("d", "1", 1.);
    f.kind = "Końcowa".into();
    let gs = [grade("a", "4", 1.), grade("b", "2", 1.), c, f];
    assert_eq!(overall(&gs, &p, 0), Some(4.5));
    assert_eq!(overall(&gs, &p, 1), Some(3.));
    assert_eq!(mean(&gs, &p, "", 0, false, "Końcowa").result(), Some(1.));
    p.0.insert("omit:Polski".into(), "1".into());
    assert_eq!(overall(&gs, &p, 0), Some(3.))
}
#[test]
fn simulator() {
    let m = Mean {
        sum: 8.,
        den: 2.,
        count: 2,
    };
    assert_eq!(m.fives(4.75, 1., 5.), Some(6));
    assert_eq!(m.fives(5., 1., 5.), None);
    assert_eq!(m.need(4.5, 2.), 5.);
    assert_eq!(m.fives(3., 1., 5.), Some(0))
}
#[test]
fn history_silent_and_dedup() {
    let c = cache();
    let a = grade("1", "3", 2.);
    incoming(&c, "grades", vec![a.clone()]);
    assert!(events(&c, false).unwrap().is_empty());
    let b = grade("2", "4+", 3.);
    for _ in 0..3 {
        incoming(&c, "grades", vec![a.clone(), b.clone()])
    }
    let e = events(&c, true).unwrap();
    assert_eq!(e.len(), 1);
    assert!(e[0].body.contains("3,00 → 3,90"));
    assert_eq!(newgrades(&c), 1)
}
#[test]
fn correction_and_edit() {
    let c = cache();
    let a = grade("1", "nb", 1.);
    incoming(&c, "grades", vec![a.clone()]);
    let mut b = grade("2", "6", 2.);
    b.replaces = "1".into();
    incoming(&c, "grades", vec![a.clone(), b.clone()]);
    assert!(events(&c, true).unwrap()[0].body.contains("nb → 6"));
    b.value = "5".into();
    incoming(&c, "grades", vec![a, b]);
    assert_eq!(events(&c, true).unwrap().len(), 2)
}
#[test]
fn delayed_first_mailbox_and_read_change() {
    let c = cache();
    incoming(&c, "grades", vec![]);
    let mut mail = Item {
        id: "m".into(),
        unread: true,
        ..Default::default()
    };
    incoming(&c, "messages", vec![mail.clone()]);
    mail.unread = false;
    incoming(&c, "messages", vec![mail]);
    assert!(events(&c, true).unwrap().is_empty())
}
#[test]
fn quiet_crosses_midnight() {
    let mut p = Pref::default();
    p.0.insert("quiet".into(), "1".into());
    assert!(p.quiet(23) && p.quiet(0) && p.quiet(6));
    assert!(!p.quiet(7) && !p.quiet(16))
}
#[test]
fn dnd_keeps_history() {
    let c = cache();
    let mut p = Pref::default();
    p.0.insert("dnd".into(), "1".into());
    save(&c, "pref", &p).unwrap();
    incoming(&c, "grades", vec![]);
    incoming(&c, "grades", vec![grade("a", "5", 1.)]);
    assert_eq!(events(&c, false).unwrap().len(), 1);
    assert!(events(&c, true).unwrap().is_empty())
}
#[test]
fn reminder_once() {
    let c = cache();
    let i = Item {
        id: "e".into(),
        date: today().to_string(),
        name: "Kartkówka".into(),
        ..Default::default()
    };
    for _ in 0..4 {
        incoming(&c, "calendar", vec![i.clone()])
    }
    assert_eq!(events(&c, true).unwrap().len(), 1)
}
#[test]
fn cancelled_lesson() {
    let c = cache();
    let mut i = Item {
        id: "1".into(),
        date: (today() + chrono::Duration::days(1)).to_string(),
        ..Default::default()
    };
    incoming(&c, "schedule", vec![i.clone()]);
    i.kind = "Odwołana".into();
    incoming(&c, "schedule", vec![i]);
    assert!(events(&c, true).unwrap()[0].title.contains("Odwołana"))
}

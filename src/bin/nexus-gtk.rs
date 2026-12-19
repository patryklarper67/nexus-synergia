use chrono::{Datelike, NaiveDate};
use gtk::{
    gdk, gio, glib,
    prelude::*,
    Align, ApplicationWindow, Box as B, Button, Entry, Label,
    Orientation::{Horizontal as H, Vertical as V},
};
use nexus::*;
use std::{
    cell::{Cell, RefCell},
    io::Write,
    process::{Command, Stdio},
    rc::Rc,
    time::Duration,
};
#[path = "../icons.rs"]
mod icons;
const COLORS: [&str; 6] = [
    "#F9DF86", "#FFB58A", "#CDB8F5", "#C8E99A", "#A8DDF3", "#F2B9C8",
];
fn class(w: &impl IsA<gtk::Widget>, css: &str) {
    for c in css.split_whitespace() {
        w.add_css_class(c)
    }
}
fn bx(o: gtk::Orientation, spacing: i32, css: &str) -> B {
    let b = B::new(o, spacing);
    class(&b, css);
    b
}
fn h(s: i32) -> B {
    bx(H, s, "")
}
fn v(s: i32) -> B {
    bx(V, s, "")
}
fn spacer() -> B {
    let b = h(0);
    b.set_hexpand(true);
    b
}
fn lab(s: &str, css: &str) -> Label {
    let l = Label::new(Some(s));
    l.set_xalign(0.);
    l.set_valign(Align::Center);
    class(&l, css);
    l
}
fn cut(s: &str, css: &str) -> Label {
    let l = lab(s, css);
    l.set_ellipsize(gtk::pango::EllipsizeMode::End);
    l.set_max_width_chars(24);
    l.set_hexpand(true);
    l.set_tooltip_text(Some(s));
    l
}
fn wrap(s: &str, css: &str) -> Label {
    let l = lab(s, css);
    l.set_wrap(true);
    l.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    l.set_max_width_chars(49);
    l.set_hexpand(true);
    l
}
fn icon(name: &str, size: i32) -> gtk::Image {
    let loader = gtk::gdk_pixbuf::PixbufLoader::with_type("svg");
    if let Ok(l) = loader {
        l.set_size(size * 2, size * 2);
        if l.write(icons::svg(name).as_bytes()).is_ok() && l.close().is_ok() {
            if let Some(px) = l.pixbuf() {
                let i = gtk::Image::from_paintable(Some(&gdk::Texture::for_pixbuf(&px)));
                i.set_pixel_size(size);
                return i;
            }
        }
    }
    gtk::Image::from_icon_name("image-missing-symbolic")
}
fn press(w: &impl IsA<gtk::Widget>, css: &str, f: impl Fn() + 'static) -> Button {
    let b = Button::new();
    b.set_child(Some(w));
    class(&b, css);
    b.set_cursor_from_name(Some("pointer"));
    b.connect_clicked(move |_| f());
    b
}
fn btn(s: &str, css: &str, f: impl Fn() + 'static) -> Button {
    press(&lab(s, ""), css, f)
}
fn tool(n: &str, t: &str, f: impl Fn() + 'static) -> Button {
    let b = press(&icon(n, 16), "slim", f);
    b.set_tooltip_text(Some(t));
    b
}
fn scroll(w: &impl IsA<gtk::Widget>) -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder()
        .child(w)
        .hexpand(true)
        .vexpand(true)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .build()
}
fn row() -> B {
    bx(H, 11, "row")
}
fn dot(n: usize) -> B {
    let b = bx(H, 0, &format!("dot c{}", n % 6));
    b.set_valign(Align::Center);
    b
}
fn heading(s: &str) -> B {
    let b = h(8);
    b.append(&cut(s, "head"));
    b
}
fn combo(strings: &[String], selected: usize) -> gtk::DropDown {
    let data: Vec<_> = strings.iter().map(|x| x.as_str()).collect();
    let w = gtk::DropDown::from_strings(&data);
    w.set_selected(selected as u32);
    w
}
fn spin(lo: f64, hi: f64, step: f64, x: f64) -> gtk::SpinButton {
    let s = gtk::SpinButton::with_range(lo, hi, step);
    s.set_value(x);
    s
}
fn command(demo: bool, a: &str) -> Command {
    let mut cmd = Command::new(exe("nexus"));
    if demo {
        cmd.arg("--demo");
    }
    cmd.arg(a);
    cmd
}
fn launch(demo: bool, a: &str) {
    let mut cmd = Command::new(launcher());
    if demo {
        cmd.arg("--demo");
    }
    cmd.arg(a);
    std::thread::spawn(move || {
        let _ = cmd.status();
    });
}
fn chart(points: &[(String, f64)], height: i32) -> gtk::DrawingArea {
    let area = gtk::DrawingArea::new();
    area.set_content_height(height);
    area.set_hexpand(true);
    let data: Vec<_> = points.iter().map(|x| x.1).collect();
    area.set_draw_func(move |_, c, w, h| {
        if data.len() < 2 {
            return;
        }
        let min = data.iter().copied().fold(6., f64::min);
        let max = data.iter().copied().fold(0., f64::max);
        c.set_source_rgba(0.13, 0.14, 0.16, 0.8);
        c.set_line_width(1.7);
        c.set_line_join(gtk::cairo::LineJoin::Round);
        for (i, n) in data.iter().enumerate() {
            let x = 4. + (w as f64 - 8.) * i as f64 / (data.len() - 1) as f64;
            let y = 4. + (h as f64 - 8.) * (max - n) / (max - min).max(0.12);
            if i == 0 {
                c.move_to(x, y)
            } else {
                c.line_to(x, y)
            }
            if i + 1 == data.len() {
                let _ = c.stroke();
                c.arc(x, y, 3., 0., 6.284);
                let _ = c.fill();
            }
        }
    });
    area
}
fn cover(n: usize) -> gtk::DrawingArea {
    let a = gtk::DrawingArea::new();
    a.set_content_width(78);
    a.set_content_height(100);
    a.set_valign(Align::Center);
    class(&a, &format!("book c{n}"));
    a.set_draw_func(move |_, c, _, _| {
        c.set_line_width(1.1);
        c.set_source_rgba(0.1, 0.12, 0.15, 0.62);
        c.move_to(8., 1.);
        c.line_to(8., 99.);
        let _ = c.stroke();
        for i in 0..6 {
            let t = i as f64 * 0.22;
            c.save().ok();
            c.translate(43., 49.);
            c.rotate(t);
            c.scale(1., 0.46);
            c.arc(0., 0., 28., 0., std::f64::consts::TAU);
            let _ = c.stroke();
            c.restore().ok();
        }
        c.move_to(17., 85.);
        c.line_to(39., 85.);
        let _ = c.stroke();
        c.arc(63., 14., 3., 0., std::f64::consts::TAU);
        let _ = c.fill();
    });
    a
}
#[derive(Clone)]
struct Ui(Rc<State>);
struct State {
    win: glib::WeakRef<ApplicationWindow>,
    db: rusqlite::Connection,
    d: RefCell<Data>,
    p: RefCell<Pref>,
    page: RefCell<String>,
    sub: RefCell<String>,
    sem: Cell<u8>,
    date: Cell<Option<NaiveDate>>,
    week: Cell<bool>,
    recent: Cell<bool>,
    demo: bool,
    widget: bool,
    css: gtk::CssProvider,
    busy: Cell<bool>,
    status: RefCell<String>,
    stack: glib::WeakRef<gtk::Stack>,
    sim: RefCell<Vec<Item>>,
    version: Cell<i64>,
    previous: Cell<Option<f64>>,
}
impl std::ops::Deref for Ui {
    type Target = State;
    fn deref(&self) -> &State {
        &self.0
    }
}
impl Ui {
    fn go(&self, k: &str) {
        if k == "login" && self.demo {
            return;
        }
        if self.page.borrow().as_str() == "grades" && k != "grades" {
            self.sub.borrow_mut().clear();
            self.sim.borrow_mut().clear();
        }
        if let Ok(d) = read(&self.db, "data") {
            self.d.replace(d);
        }
        self.page.replace(k.into());
        self.status.borrow_mut().clear();
        if k == "grades" {
            let _ = self.db.execute(
                "UPDATE events SET unread=0,pending=0 WHERE section='grades'",
                [],
            );
        }
        self.render()
    }
    fn nav(&self, k: &str) -> impl Fn() + 'static {
        let u = self.clone();
        let k = k.to_owned();
        move || u.go(&k)
    }
    fn pref(&self, k: &str, value: String) {
        self.p.borrow_mut().0.insert(k.into(), value);
        if let Err(e) = save(&self.db, "pref", &*self.p.borrow()) {
            self.status.replace(e.to_string());
        }
    }
    fn color(&self, s: &str) -> usize {
        self.p
            .borrow()
            .n(&format!("color:{s}"), s.bytes().map(i64::from).sum::<i64>()) as usize
            % 6
    }
    fn css(&self) {
        let p = self.p.borrow();
        let mut css = include_str!("../../assets/style.css").to_owned();
        css+=&format!(".nexus {{ font-size:{}px; }} .glass {{ background-color:rgba(245,245,242,{});border-radius:{}px; }} .side,.rail {{ background-color:rgba(255,255,255,{}); }}",p.n("font",13),p.n("glass",65)as f64/100.,p.n("radius",24),p.n("panels",24)as f64/100.);
        for (i, s) in COLORS.iter().enumerate() {
            let x = p.s(&format!("tile:{i}"), s);
            let color: &str = if x.len() == 7
                && x.starts_with('#')
                && x[1..].bytes().all(|b| b.is_ascii_hexdigit())
            {
                &x
            } else {
                s
            };
            css += &format!(".nexus .c{i}, .nexus button.tile.c{i} {{background-color:{color};}}")
        }
        self.css.load_from_string(&css);
        let ms = p.n("speed", 170).clamp(0, 250) as u32;
        if let Some(stack) = self.stack.upgrade() {
            stack.set_transition_duration(ms);
        }
        if let Some(s) = gtk::Settings::default() {
            s.set_gtk_enable_animations(ms > 0);
            s.set_gtk_application_prefer_dark_theme(false);
        }
    }
    fn reload(&self) {
        if let Ok(d) = read(&self.db, "data") {
            self.d.replace(d);
        }
        if let Ok(p) = read(&self.db, "pref") {
            self.p.replace(p);
        }
        self.render()
    }
    fn worker(&self, mut cmd: Command, input: Option<Vec<u8>>, on_done: &'static str) {
        if self.busy.replace(true) {
            return;
        }
        self.status.replace("Trwa operacja…".into());
        self.render();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let r = (|| -> anyhow::Result<String> {
                let mut child = cmd
                    .stdin(Stdio::piped())
                    .stderr(Stdio::piped())
                    .stdout(Stdio::null())
                    .spawn()?;
                if let Some(data) = input {
                    child.stdin.take().unwrap().write_all(&data)?
                }
                let out = child.wait_with_output()?;
                if !out.status.success() {
                    anyhow::bail!("{}", String::from_utf8_lossy(&out.stderr).trim())
                }
                Ok(on_done.into())
            })();
            let _ = tx.send(r);
        });
        let u = self.clone();
        glib::timeout_add_local(Duration::from_millis(180), move || match rx.try_recv() {
            Ok(r) => {
                u.busy.set(false);
                match r {
                    Ok(v) if v == "erase" => {
                        if let Some(w) = u.win.upgrade() {
                            if let Some(a) = w.application() {
                                a.quit()
                            }
                        }
                        return glib::ControlFlow::Break;
                    }
                    Ok(v) => {
                        if v == "login" {
                            u.page.replace("overview".into());
                            u.status.borrow_mut().clear();
                        } else {
                            u.status.replace(v);
                        }
                    }
                    Err(e) => {
                        u.status.replace(e.to_string());
                    }
                }
                u.reload();
                glib::ControlFlow::Break
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
            Err(_) => {
                u.busy.set(false);
                glib::ControlFlow::Break
            }
        });
    }
    fn top(&self) -> B {
        let bar = h(4);
        let handle = gtk::WindowHandle::new();
        handle.set_hexpand(true);
        let t = h(8);
        t.append(&lab(
            if self.demo {
                "NEXUS   /   DEMO"
            } else {
                "NEXUS"
            },
            "kicker",
        ));
        t.append(&spacer());
        t.append(&lab(&day(today()), "muted"));
        handle.set_child(Some(&t));
        bar.append(&handle);
        if !self.widget {
            let u = self.clone();
            bar.append(&tool("minus", "Minimalizuj", move || {
                if let Some(w) = u.win.upgrade() {
                    w.minimize()
                }
            }));
            let u = self.clone();
            bar.append(&tool("maximize-2", "Maksymalizuj", move || {
                if let Some(w) = u.win.upgrade() {
                    if w.is_maximized() {
                        w.unmaximize()
                    } else {
                        w.maximize()
                    }
                }
            }));
        }
        let u = self.clone();
        bar.append(&tool("x", "Zamknij", move || {
            if let Some(w) = u.win.upgrade() {
                w.close()
            }
        }));
        bar
    }
    fn render(&self) {
        self.css();
        let d = self.d.borrow();
        let p = self.p.borrow();
        let k = self.page.borrow().clone();
        let root = bx(H, 0, "glass");
        root.set_overflow(gtk::Overflow::Hidden);
        if p.on("compact") {
            class(&root, "compact")
        }
        if p.n("speed", 170) == 0 {
            class(&root, "still")
        }
        if self.widget {
            root.append(&self.mini(&d, &p))
        } else if d.time == 0 || k == "login" {
            root.append(&self.login(&d))
        } else {
            root.append(&self.side(&d, &p, &k));
            let main = bx(V, 14, "main");
            main.set_hexpand(true);
            main.append(&self.top());
            let status = self.status.borrow().clone();
            let err = get(&self.db, "error").ok().flatten().unwrap_or_default();
            let msg = if !status.is_empty()
                && (err.is_empty() || self.busy.get() || status != "Odświeżono")
            {
                status
            } else if !err.is_empty() {
                format!("Dane lokalne · {err}")
            } else if !d.warnings.is_empty() {
                format!("Nie odświeżono: {}", d.warnings.join(", "))
            } else {
                String::new()
            };
            if !msg.is_empty() {
                main.append(&wrap(&msg, "warning"))
            }
            let page = match k.as_str() {
                "overview" => self.overview(&d, &p),
                "grades" => self.grades_view(&d, &p),
                "schedule" => self.plan(&d),
                "stats" => self.stats(&d, &p),
                "settings" => self.settings(&d, &p),
                "history" => self.activity(false),
                _ => self.feed(&d, &p, &k),
            };
            main.append(&scroll(&page));
            root.append(&main);
            if !p.on("norail") && k != "history" {
                let rail = bx(V, 12, "rail");
                rail.set_width_request(238);
                let a = heading("Aktywność");
                a.append(&tool(
                    "arrow-up-right",
                    "Pełna historia",
                    self.nav("history"),
                ));
                rail.append(&a);
                let list = scroll(&self.activity(true));
                list.set_hexpand(false);
                rail.append(&list);
                root.append(&rail);
                if let Some(w) = self.win.upgrade() {
                    rail.set_visible(w.width() == 0 || w.width() >= 1000);
                    let weak = rail.downgrade();
                    let weakwin = w.downgrade();
                    glib::timeout_add_local(Duration::from_millis(400), move || {
                        if let (Some(b), Some(win)) = (weak.upgrade(), weakwin.upgrade()) {
                            b.set_visible(win.width() >= 1000);
                            glib::ControlFlow::Continue
                        } else {
                            glib::ControlFlow::Break
                        }
                    });
                }
            }
        }
        let Some(stack) = self.stack.upgrade() else {
            return;
        };
        let old = stack.visible_child();
        stack.add_child(&root);
        stack.set_visible_child(&root);
        if let Some(x) = old {
            let weak = stack.downgrade();
            glib::timeout_add_local_once(Duration::from_millis(270), move || {
                if let Some(s) = weak.upgrade() {
                    s.remove(&x)
                }
            });
        }
    }
    fn login(&self, d: &Data) -> B {
        let outer = bx(V, 12, "intro");
        outer.set_hexpand(true);
        outer.append(&self.top());
        let form = bx(V, 14, "sheet intro");
        form.set_valign(Align::Center);
        form.set_vexpand(true);
        form.set_halign(Align::Center);
        form.set_width_request(366);
        let t = h(14);
        t.append(&icon("logo", 54));
        let txt = v(3);
        txt.append(&lab("Librus Synergia", "hero"));
        txt.append(&lab("NEXUS   /   Logowanie", "muted"));
        t.append(&txt);
        form.append(&t);
        form.append(&wrap("Wpisz dane ucznia do Synergii. Sesja zostanie zapisana w systemowym magazynie sekretów.","muted"));
        let user = Entry::builder().placeholder_text("Login Synergii").build();
        let pass = gtk::PasswordEntry::builder()
            .placeholder_text("Hasło")
            .show_peek_icon(true)
            .build();
        form.append(&user);
        form.append(&pass);
        let remember = gtk::CheckButton::with_label("Zapisz też hasło w Secret Service");
        form.append(&remember);
        let u = self.clone();
        let action = btn("Zaloguj i pobierz dane", "tile c0 bold", move || {
            if user.text().trim().is_empty() || pass.text().is_empty() {
                u.status.replace("Wypełnij oba pola.".into());
                u.render();
                return;
            }
            let buf = serde_json::to_vec(&(
                user.text().trim(),
                pass.text().as_str(),
                remember.is_active(),
            ))
            .unwrap();
            pass.set_text("");
            u.worker(command(false, "--authenticate"), Some(buf), "login")
        });
        action.set_sensitive(!self.busy.get());
        form.append(&action);
        let msg = self.status.borrow().clone();
        if !msg.is_empty() {
            form.append(&wrap(&msg, "warning"))
        }
        if d.time > 0 {
            form.append(&btn(
                "Wróć do zapisanych danych",
                "solid",
                self.nav("overview"),
            ))
        } else {
            form.append(&btn("Otwórz osobny tryb demonstracyjny", "solid", || {
                launch(true, "--overview")
            }))
        }
        outer.append(&form);
        outer
    }
    fn side(&self, d: &Data, p: &Pref, k: &str) -> B {
        let col = bx(V, 9, "side");
        col.set_width_request(166);
        let user = bx(H, 9, "pad");
        let tag = d
            .name
            .split_whitespace()
            .take(2)
            .filter_map(|s| s.chars().next())
            .collect::<String>();
        let path = p.s("photo", "");
        if let Ok(px) = gtk::gdk_pixbuf::Pixbuf::from_file_at_scale(path, 72, 72, true) {
            let im = gtk::Image::from_paintable(Some(&gdk::Texture::for_pixbuf(&px)));
            im.set_pixel_size(36);
            user.append(&im)
        } else {
            let avatar = lab(&tag, "avatar c5");
            avatar.set_xalign(0.5);
            user.append(&avatar)
        }
        let name = v(1);
        name.append(&cut(&d.name, "bold"));
        name.append(&cut(&d.class, "muted"));
        user.append(&name);
        col.append(&user);
        let list = v(2);
        for &(id, t, n) in &PAGES[..11] {
            let line = h(10);
            line.append(&icon(n, 16));
            line.append(&cut(t, ""));
            let b = press(&line, if k == id { "selected" } else { "" }, self.nav(id));
            if p.on("compact") {
                class(&b, "tight")
            }
            list.append(&b)
        }
        let fav = bx(V, 2, "pad");
        fav.append(&lab("ULUBIONE", "kicker"));
        let mut any = false;
        for sub in d.subjects() {
            if !p.on(&format!("fav:{sub}")) {
                continue;
            }
            any = true;
            let line = h(9);
            line.append(&dot(self.color(&sub)));
            line.append(&cut(&sub, "muted"));
            let u = self.clone();
            fav.append(&press(&line, "slim", move || {
                u.sub.replace(sub.clone());
                u.sim.borrow_mut().clear();
                u.go("grades")
            }))
        }
        if !any {
            fav.append(&wrap("Użyj gwiazdki w ocenach.", "muted"))
        }
        list.append(&fav);
        let sc = scroll(&list);
        sc.set_hexpand(false);
        col.append(&sc);
        if !d.lucky.is_empty() {
            col.append(&lab(&format!("Szczęśliwy numer · {}", d.lucky), "chip c3"))
        }
        col.append(&lab(&stamp(d.time), "muted"));
        let bottom = h(4);
        let l = h(8);
        l.append(&icon("settings-2", 16));
        l.append(&lab("Ustawienia", ""));
        bottom.append(&press(&l, "", self.nav("settings")));
        bottom.append(&spacer());
        let u = self.clone();
        bottom.append(&tool("refresh-cw", "Odśwież", move || {
            if u.demo {
                u.reload()
            } else {
                u.worker(command(false, "--sync"), None, "Odświeżono")
            }
        }));
        col.append(&bottom);
        col
    }
    fn activity(&self, short: bool) -> B {
        let b = v(9);
        let items = events(&self.db, false).unwrap_or_default();
        if !short {
            let t = heading("Historia aktywności");
            let u = self.clone();
            t.append(&btn("Oznacz przeczytane", "solid", move || {
                let _ = u.db.execute("UPDATE events SET unread=0,pending=0", []);
                u.render()
            }));
            b.append(&t)
        }
        if items.is_empty() {
            b.append(&wrap(
                "Tutaj zobaczysz zmiany od pierwszej synchronizacji.",
                "muted",
            ))
        }
        for e in items.into_iter().take(if short { 12 } else { usize::MAX }) {
            let line = h(9);
            let (n, _, ic) = PAGES
                .iter()
                .find(|r| r.0 == e.section)
                .copied()
                .unwrap_or(PAGES[0]);
            let bubble = icon(ic, 15);
            class(
                &bubble,
                &format!(
                    "bubble c{}",
                    match n {
                        "grades" => 3,
                        "messages" => 4,
                        "schedule" => 1,
                        "calendar" => 2,
                        _ => 5,
                    }
                ),
            );
            bubble.set_valign(Align::Start);
            line.append(&bubble);
            let content = v(4);
            let title = h(4);
            title.append(&cut(&e.title, "bold"));
            if e.unread {
                let dot = bx(H, 0, "ping");
                dot.set_valign(Align::Center);
                title.append(&dot)
            }
            content.append(&title);
            let body = wrap(&e.body, "muted");
            if short {
                body.set_lines(2);
                body.set_ellipsize(gtk::pango::EllipsizeMode::End);
                body.set_max_width_chars(20)
            }
            content.append(&body);
            content.append(&lab(&stamp(e.ts), "small muted"));
            line.append(&content);
            let u = self.clone();
            b.append(&press(&line, "activity", move || {
                let _ =
                    u.db.execute("UPDATE events SET unread=0,pending=0 WHERE id=?", [e.id]);
                u.go(&e.section)
            }))
        }
        b
    }

    fn mini(&self, d: &Data, p: &Pref) -> B {
        let b = bx(V, 8, "mini");
        b.set_hexpand(true);
        b.append(&self.top());
        let line = h(14);
        line.append(&lab(&fmt(overall(d.grades(), p, 0)), "metric chip c0"));
        let next = v(3);
        if let Some(i) = d.next() {
            next.append(&cut(&i.subject, "bold"));
            next.append(&cut(
                &format!("{} · {} · sala {}", date(&i.date), i.start, i.room),
                "muted",
            ))
        } else {
            next.append(&cut("Brak lekcji", "muted"))
        }
        line.append(&next);
        b.append(&line);
        let demo = self.demo;
        b.append(&btn(
            &format!(
                "{} nowych ocen    ·    {} wiadomości",
                newgrades(&self.db),
                d.unread()
            ),
            "solid",
            move || launch(demo, "--overview"),
        ));
        b
    }
    fn overview(&self, d: &Data, p: &Pref) -> B {
        let b = v(18);
        let top = h(18);
        let info = v(5);
        info.set_hexpand(true);
        if let Some(i) = d.next() {
            let active = i.date == today().to_string() && i.start <= hm();
            let when = if active { "TERAZ" } else { "NASTĘPNA LEKCJA" };
            info.append(&lab(
                &format!(
                    "{}    /    {}    {} – {}",
                    when,
                    date(&i.date),
                    i.start,
                    i.end
                ),
                "kicker",
            ));
            info.append(&cut(&i.subject, "hero"));
            if !i.body.is_empty() {
                info.append(&cut(&i.body, ""))
            }
            info.append(&cut(
                &format!("Sala {}  ·  {}  {}", i.room, i.teacher, i.kind),
                "muted",
            ));
            if active {
                let progress = gtk::ProgressBar::new();
                let left = minute(&i.end) - minute(&hm());
                let dur = (minute(&i.end) - minute(&i.start)).max(1);
                progress.set_fraction((1. - left as f64 / dur as f64).clamp(0., 1.));
                info.append(&progress);
                info.append(&lab(&format!("Do przerwy · {left} min"), "muted"))
            }
            top.append(&cover(self.color(&i.subject)));
        } else {
            info.append(&lab("Plan lekcji", "hero"));
            info.append(&wrap(
                "Brak nadchodzących zajęć w zapisanym planie.",
                "muted",
            ))
        }
        top.append(&info);
        b.append(&top);
        let trend = trend(&self.db).unwrap_or_default();
        let avg = overall(d.grades(), p, 0);
        let avg_text = fmt(avg);
        let past = (today() - chrono::Duration::days(7)).to_string();
        let delta = avg
            .zip(trend.iter().rev().find(|x| x.0 <= past))
            .map(|(x, y)| format!("{:+.2} od ub. tyg.", x - y.1).replace('.', ","))
            .unwrap_or_else(|| "Ze średnich przedmiotów".into());
        let tiles = [
            ("ŚREDNIA", avg_text, "stats", "activity"),
            (
                "FREKWENCJA",
                format!("{}%", fmt(d.attendance(""))),
                "attendance",
                "list-checks",
            ),
            (
                "SPRAWDZIANY",
                d.list("calendar")
                    .iter()
                    .filter(|i| i.exam() && i.date >= today().to_string())
                    .count()
                    .to_string(),
                "calendar",
                "calendar-check",
            ),
            (
                "NOWE OCENY",
                newgrades(&self.db).to_string(),
                "grades",
                "graduation-cap",
            ),
            ("WIADOMOŚCI", d.unread().to_string(), "messages", "mail"),
        ];
        let grid = gtk::Grid::builder()
            .column_spacing(10)
            .row_spacing(10)
            .column_homogeneous(true)
            .build();
        let mut order: Vec<_> = (0..5).filter(|i| !p.on(&format!("hide:{i}"))).collect();
        order.sort_by_key(|i| p.n(&format!("order:{i}"), *i as i64));
        let positions: &[(i32, i32, i32)] = match order.len() {
            5 => &[(0, 0, 2), (2, 0, 1), (0, 1, 1), (1, 1, 1), (2, 1, 1)],
            4 => &[(0, 0, 1), (1, 0, 1), (0, 1, 1), (1, 1, 1)],
            3 => &[(0, 0, 2), (0, 1, 1), (1, 1, 1)],
            2 => &[(0, 0, 1), (1, 0, 1)],
            _ => &[(0, 0, 1)],
        };
        for (slot, i) in order.into_iter().enumerate() {
            let (x, y, w) = positions[slot];
            let (name, value, k, ic) = &tiles[i];
            let tile = v(9);
            let l = h(4);
            l.append(&cut(name, "kicker"));
            l.append(&icon(ic, 16));
            tile.append(&l);
            let l = h(8);
            let num = lab(value, if i == 0 { "major" } else { "metric" });
            l.append(&num);
            if i == 0 {
                let old = self.previous.replace(avg);
                if let (Some(old), Some(new)) = (old, avg) {
                    if (new - old).abs() > 0.001 && p.n("speed", 170) > 0 {
                        let weak = num.downgrade();
                        let mut n = 0;
                        glib::timeout_add_local(Duration::from_millis(20), move || {
                            n += 1;
                            if let Some(label) = weak.upgrade() {
                                label.set_label(&fmt(Some(old + (new - old) * n as f64 / 8.)))
                            }
                            if n < 8 {
                                glib::ControlFlow::Continue
                            } else {
                                glib::ControlFlow::Break
                            }
                        });
                    }
                }
                if w > 1 && trend.len() >= 2 {
                    l.append(&chart(&trend[trend.len().saturating_sub(28)..], 34))
                }
            }
            tile.append(&l);
            tile.append(&cut(
                [
                    &delta,
                    "Wpisy z dziennika",
                    "Nadchodzące",
                    "Od ostatniego odczytu",
                    "Nieprzeczytane",
                ][i],
                "small",
            ));
            let button = press(&tile, &format!("tile c{i}"), self.nav(k));
            button.set_hexpand(true);
            grid.attach(&button, x, y, w, 1)
        }
        b.append(&grid);
        let tabs = h(4);
        for (recent, name) in [(false, "Plan dnia"), (true, "Ostatnie oceny")] {
            let u = self.clone();
            tabs.append(&btn(
                name,
                if recent == self.recent.get() {
                    "selected"
                } else {
                    ""
                },
                move || {
                    u.recent.set(recent);
                    u.render()
                },
            ))
        }
        tabs.append(&spacer());
        tabs.append(&tool(
            "arrow-up-right",
            "Pokaż wszystko",
            self.nav(if self.recent.get() {
                "grades"
            } else {
                "schedule"
            }),
        ));
        b.append(&tabs);
        let list = v(0);
        if self.recent.get() {
            for i in d.grades().iter().take(7) {
                list.append(&self.grade_line(i, d))
            }
        } else {
            let date = d
                .next()
                .map(|i| i.date.clone())
                .unwrap_or_else(|| today().to_string());
            if date != today().to_string() {
                list.append(&lab(
                    &format!("Następny dzień zajęć · {}", crate::date(&date)),
                    "muted",
                ))
            }
            self.lessons(&list, d, &date)
        }
        b.append(&list);
        b
    }
    fn lessons(&self, b: &B, d: &Data, date: &str) {
        let mut any = false;
        for i in d.list("schedule").iter().filter(|i| i.date == date) {
            any = true;
            let l = row();
            l.append(&dot(self.color(&i.subject)));
            l.append(&lab(&format!("{} – {}", i.start, i.end), "small"));
            let name = v(2);
            name.append(&cut(&i.subject, "bold"));
            name.append(&cut(&format!("{}  {}", i.teacher, i.body), "muted"));
            l.append(&name);
            if !i.kind.is_empty() {
                l.append(&lab(&i.kind, "chip c5 small"))
            } else if i.live() && i.date == today().to_string() && i.start <= hm() {
                l.append(&lab("Teraz", "chip c3 small"))
            }
            l.append(&lab(&i.room, "bold"));
            if i.kind == "Odwołana" {
                class(&l, "dim")
            }
            b.append(&l)
        }
        if !any {
            b.append(&lab("Brak zajęć w zapisanym planie.", "muted"))
        }
    }
    fn plan(&self, d: &Data) -> B {
        let b = v(12);
        let focus = self
            .date
            .get()
            .or_else(|| d.next().and_then(|i| i.date.parse().ok()))
            .unwrap_or_else(today);
        let week = self.week.get();
        let title = heading("Plan lekcji");
        for (n, x) in [("Dzień", false), ("Tydzień", true)] {
            let u = self.clone();
            title.append(&btn(
                n,
                if week == x { "selected" } else { "" },
                move || {
                    u.week.set(x);
                    u.render()
                },
            ))
        }
        b.append(&title);
        let line = h(7);
        for i in [-1, 0, 1] {
            let u = self.clone();
            let go = move || {
                u.date.set(if i == 0 {
                    Some(today())
                } else {
                    Some(focus + chrono::Duration::days(i * if week { 7 } else { 1 }))
                });
                u.render()
            };
            if i == 0 {
                line.append(&btn("Dziś", "solid", go))
            } else {
                line.append(&tool(
                    if i < 0 {
                        "chevron-left"
                    } else {
                        "chevron-right"
                    },
                    "Zmień okres",
                    go,
                ))
            }
        }
        let tomorrow = (today() + chrono::Duration::days(1)).to_string();
        let first = d
            .list("schedule")
            .iter()
            .find(|i| i.date == tomorrow && i.kind != "Odwołana")
            .map(|i| i.start.as_str())
            .unwrap_or("brak zajęć w planie");
        line.append(&cut(&format!("Jutro · {first}"), "muted"));
        b.append(&line);
        if let Some(last) = d
            .list("schedule")
            .iter()
            .rev()
            .find(|i| i.date == today().to_string() && i.live())
        {
            b.append(&lab(
                &format!("Do końca zajęć · {} min", minute(&last.end) - minute(&hm())),
                "bold",
            ))
        }
        let start = if week {
            focus - chrono::Duration::days(focus.weekday().num_days_from_monday() as i64)
        } else {
            focus
        };
        for n in 0..if week { 7 } else { 1 } {
            let date = start + chrono::Duration::days(n);
            b.append(&lab(&day(date), "head"));
            self.lessons(&b, d, &date.to_string())
        }
        b
    }
    fn grade_line(&self, i: &Item, d: &Data) -> gtk::Expander {
        let line = row();
        line.append(&lab(&i.value, &format!("chip c{}", self.color(&i.subject))));
        let name = v(2);
        name.append(&cut(&i.subject, "bold"));
        let old = d.grades().iter().find(|g| g.id == i.replaces);
        let after = d.grades().iter().find(|g| g.replaces == i.id);
        let detail = if let Some(x) = old {
            format!("Poprawa {} → {}", x.value, i.value)
        } else if let Some(x) = after {
            format!("Poprawiono na {}", x.value)
        } else {
            i.kind.clone()
        };
        name.append(&cut(&format!("{}  {}", i.name, detail), "muted"));
        line.append(&name);
        line.append(&lab(
            &format!("w. {}    {}", i.weight, date(&i.date)),
            "muted",
        ));
        let exp = gtk::Expander::new(None);
        exp.set_label_widget(Some(&line));
        exp.set_hexpand(true);
        let desc = format!(
            "{} · {} · Semestr {}{}\n{} {}",
            i.date,
            i.teacher,
            i.sem,
            if i.skip {
                " · poza średnią szkoły"
            } else {
                ""
            },
            detail,
            i.body
        );
        exp.set_child(Some(&wrap(desc.trim(), "sheet")));
        exp
    }
    fn grades_view(&self, d: &Data, p: &Pref) -> B {
        let b = v(12);
        let t = heading("Oceny");
        let u = self.clone();
        t.append(&btn("Eksport CSV", "solid", move || {
            let path = dir(u.demo).join(format!("oceny-{}.csv", now()));
            let mut cmd = command(u.demo, "--export");
            cmd.arg(&path);
            match cmd.output() {
                Ok(r) if r.status.success() => {
                    u.status.replace(format!("Zapisano {}", path.display()))
                }
                _ => u.status.replace("Nie udało się zapisać CSV.".into()),
            };
            u.render()
        }));
        b.append(&t);
        let names: Vec<_> = d.subjects().into_iter().collect();
        let tabs = h(4);
        for (i, label) in ["Cały rok", "I semestr", "II semestr"].iter().enumerate() {
            let u = self.clone();
            tabs.append(&btn(
                label,
                if self.sem.get() == i as u8 {
                    "selected"
                } else {
                    ""
                },
                move || {
                    u.sem.set(i as u8);
                    u.sim.borrow_mut().clear();
                    u.render()
                },
            ))
        }
        b.append(&tabs);
        let sub = self.sub.borrow().clone();
        let sem = self.sem.get();
        if !sub.is_empty() {
            let u = self.clone();
            b.append(&btn("Wszystkie przedmioty", "solid", move || {
                u.sub.borrow_mut().clear();
                u.sim.borrow_mut().clear();
                u.render()
            }))
        }
        if names.is_empty() {
            b.append(&lab("Brak przedmiotów.", "muted"))
        }
        for n in names {
            if !sub.is_empty() && sub != n {
                continue;
            }
            let all: Vec<_> = d
                .grades()
                .iter()
                .filter(|i| i.subject == n && (sem == 0 || sem == i.sem))
                .collect();
            let line = h(6);
            let u = self.clone();
            let target = n.clone();
            let name = h(8);
            name.append(&dot(self.color(&n)));
            name.append(&cut(&n, "bold"));
            let button = press(&name, "slim", move || {
                u.sub.replace(target.clone());
                u.sim.borrow_mut().clear();
                u.render()
            });
            button.set_hexpand(true);
            line.append(&button);
            let key = format!("fav:{n}");
            let u = self.clone();
            let fav = p.on(&key);
            let star = tool("star", "Ulubione", move || {
                u.pref(&key, if fav { "0" } else { "1" }.into());
                u.render()
            });
            if fav {
                class(&star, "c0")
            }
            line.append(&star);
            b.append(&line);
            let a = mean(d.grades(), p, &n, sem, false, "");
            let w = mean(d.grades(), p, &n, sem, true, "");
            let changed = if let Some(last) = all.iter().find(|i| i.kind.is_empty()) {
                let before: Vec<_> = d
                    .grades()
                    .iter()
                    .filter(|i| i.id != last.id)
                    .cloned()
                    .collect();
                let prior = mean(&before, p, &n, sem, !p.on("arithmetic"), "").result();
                (if p.on("arithmetic") { a } else { w })
                    .result()
                    .zip(prior)
                    .map(|(x, y)| format!("  ·  Δ {:+.2}", x - y))
                    .unwrap_or_default()
            } else {
                String::new()
            };
            b.append(&wrap(
                &format!(
                    "Ocen {}   ·   Arytmetyczna {}   ·   Ważona {}{}",
                    all.len(),
                    fmt(a.result()),
                    fmt(w.result()),
                    changed
                ),
                "muted",
            ));
            if sub.is_empty() {
                let scores = all
                    .iter()
                    .map(|i| i.value.as_str())
                    .collect::<Vec<_>>()
                    .join("    ");
                b.append(&wrap(&scores, "bold flatline"));
                continue;
            }
            b.append(&self.simulator(d, p, &n, sem));
            let note = Entry::builder()
                .placeholder_text("Lokalna notatka do przedmiotu")
                .text(p.s(&format!("note:{n}"), ""))
                .build();
            let u = self.clone();
            let k = format!("note:{n}");
            note.connect_changed(move |e| u.pref(&k, e.text().to_string()));
            b.append(&note);
            self.toggle(&b, p, &format!("omit:{n}"), "Pomiń w średniej ogólnej");
            self.number(
                &b,
                p,
                &format!("color:{n}"),
                "Kolor przedmiotu (0–5)",
                (0, 5),
                self.color(&n) as i64,
            );
            for i in all {
                b.append(&self.grade_line(i, d))
            }
        }
        b
    }
    fn simulator(&self, d: &Data, p: &Pref, sub: &str, sem: u8) -> B {
        let b = bx(V, 9, "sheet");
        b.append(&lab("Symulator ocen", "head"));
        let gs = d.grades().to_vec();
        let values: Vec<String> = "1 1+ 2- 2 2+ 3- 3 3+ 4- 4 4+ 5- 5 5+ 6- 6 nb"
            .split_whitespace()
            .map(str::to_owned)
            .collect();
        let grade = combo(&values, 12);
        let weight = spin(0.1, 100., 0.1, 1.);
        let target = spin(0.1, 6., 0.01, p.s("target", "4.75").parse().unwrap_or(4.75));
        let old: Vec<_> = gs
            .iter()
            .filter(|x| {
                x.subject == sub
                    && x.kind.is_empty()
                    && (sem == 0 || x.sem == sem)
                    && !gs
                        .iter()
                        .chain(self.sim.borrow().iter())
                        .any(|z| z.replaces == x.id)
            })
            .cloned()
            .collect();
        let mut labels = vec!["Nowa ocena".to_string()];
        labels.extend(old.iter().map(|i| {
            format!(
                "Popraw {} · {} · {}",
                i.value,
                date(&i.date),
                i.name.chars().take(18).collect::<String>()
            )
        }));
        let replace = combo(&labels, 0);
        b.append(&replace);
        let line = h(8);
        line.append(&grade);
        line.append(&lab("Waga", "muted"));
        line.append(&weight);
        line.append(&lab("Cel", "muted"));
        line.append(&target);
        b.append(&line);
        let sim = self.sim.borrow().clone();
        let mut base = gs.clone();
        base.extend(sim.clone());
        for (idx, x) in sim.iter().enumerate() {
            let u = self.clone();
            let r = bx(H, 6, "sim");
            r.append(&cut(
                &format!(
                    "{} · waga {}  {}",
                    x.value,
                    x.weight,
                    if x.replaces.is_empty() { "" } else { "poprawa" }
                ),
                "bold",
            ));
            r.append(&tool("x", "Usuń", move || {
                u.sim.borrow_mut().remove(idx);
                u.render()
            }));
            b.append(&r)
        }
        let out = wrap("", "");
        b.append(&out);
        let sub = sub.to_string();
        let p = p.clone();
        let uid = self.clone();
        let entry = Rc::new(RefCell::new(Item::default()));
        let entry2 = entry.clone();
        let g = grade.downgrade();
        let wt = weight.downgrade();
        let tg = target.downgrade();
        let rep = replace.downgrade();
        let update = Rc::new(move || {
            let (Some(grade), Some(weight), Some(target), Some(replace)) =
                (g.upgrade(), wt.upgrade(), tg.upgrade(), rep.upgrade())
            else {
                return;
            };
            let n = grade.selected() as usize;
            let idx = replace.selected() as usize;
            let r = Item {
                id: format!("sim{}", base.len()),
                subject: sub.clone(),
                sem: sem.max(1),
                value: values[n].clone(),
                weight: weight.value(),
                replaces: if idx == 0 {
                    String::new()
                } else {
                    old[idx - 1].id.clone()
                },
                ..Default::default()
            };
            let mut all = base.clone();
            all.push(r.clone());
            let weighted = !p.on("arithmetic");
            let before = mean(&base, &p, &sub, sem, weighted, "");
            let after = mean(&all, &p, &sub, sem, weighted, "");
            let w = if weighted { r.weight } else { 1. };
            let goal = target.value();
            let need = before.need(goal, w);
            let required = values
                .iter()
                .filter_map(|x| p.value(x).map(|v| (x, v)))
                .filter(|(_, v)| *v + 1e-8 >= need)
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(x, _)| x.as_str())
                .unwrap_or("poza zasięgiem");
            let fives = p
                .value("5")
                .and_then(|five| before.fives(goal, w, five))
                .map(|x| x.to_string())
                .unwrap_or("nieosiągalne".into());
            out.set_label(&format!("Z podglądem   {} → {}   ·   ogólna {} → {}\nDo celu przed podglądem · kolejna ocena min. {} lub liczba piątek: {}",fmt(before.result()),fmt(after.result()),fmt(overall(&base,&p,sem)),fmt(overall(&all,&p,sem)),required,fives));
            entry2.replace(r);
        });
        update();
        for x in [grade, replace] {
            let f = update.clone();
            x.connect_selected_notify(move |_| f());
        }
        let uid2 = self.clone();
        target.connect_value_changed(move |w| uid2.pref("target", w.value().to_string()));
        for x in [weight, target] {
            let f = update.clone();
            x.connect_value_changed(move |_| f());
        }
        let button = btn("Dodaj do symulacji", "solid", move || {
            uid.sim.borrow_mut().push(entry.borrow().clone());
            uid.render()
        });
        b.append(&button);
        b
    }

    fn stats(&self, d: &Data, p: &Pref) -> B {
        let b = v(12);
        b.append(&lab("Statystyki", "hero"));
        b.append(&wrap(
            "Obliczenia NEXUS są orientacyjne. Oceny klasyfikacyjne wystawia nauczyciel.",
            "muted",
        ));
        let gs = d.grades();
        let points = trend(&self.db).unwrap_or_default();
        if points.len() > 1 {
            b.append(&chart(&points, 92));
            b.append(&lab(
                &format!(
                    "Średnia dzienna   {} – {}",
                    points[0].0,
                    points.last().unwrap().0
                ),
                "muted",
            ))
        }
        for (name, value) in [
            (
                "Wszystkie oceny · arytmetyczna",
                mean(gs, p, "", 0, false, "").result(),
            ),
            (
                "Wszystkie oceny · ważona",
                mean(gs, p, "", 0, true, "").result(),
            ),
            ("Ze średnich przedmiotów", overall(gs, p, 0)),
            (
                "Oceny przewidywane",
                mean(gs, p, "", 0, false, "Przewidywana").result(),
            ),
            (
                "Oceny końcowe",
                mean(gs, p, "", 0, false, "Końcowa").result(),
            ),
            ("I semestr", overall(gs, p, 1)),
            ("II semestr", overall(gs, p, 2)),
        ] {
            let r = row();
            r.append(&cut(name, ""));
            r.append(&lab(&fmt(value), "bold"));
            b.append(&r)
        }
        b.append(&lab("Historia zmian ocen", "head"));
        for e in events(&self.db, false)
            .unwrap_or_default()
            .into_iter()
            .filter(|e| e.section == "grades")
        {
            b.append(&wrap(
                &format!("{} · {}\n{}", stamp(e.ts), e.title, e.body),
                "sheet",
            ))
        }
        b
    }
    fn feed(&self, d: &Data, p: &Pref, k: &str) -> B {
        let b = v(10);
        b.append(&lab(title(k), "hero"));
        if k == "attendance" {
            b.append(&lab(
                &format!("{}% · wśród sklasyfikowanych wpisów", fmt(d.attendance(""))),
                "bold",
            ));
            b.append(&wrap("Wynik może się różnić od oficjalnej frekwencji, jeśli szkoła rejestruje tylko nieobecności.","muted"));
            for n in d.subjects() {
                if let Some(x) = d.attendance(&n) {
                    let l = row();
                    l.append(&dot(self.color(&n)));
                    l.append(&cut(&n, ""));
                    l.append(&lab(&format!("{x:.1}%"), "bold"));
                    b.append(&l)
                }
            }
        }
        let items = d.list(k);
        if items.is_empty() {
            b.append(&lab("Brak zapisanych wpisów.", "muted"));
            return b;
        }
        let search = gtk::SearchEntry::new();
        search.set_placeholder_text(Some("Wyszukaj w zapisanych wpisach"));
        b.append(&search);
        let mut found = Vec::new();
        let mut entries: Vec<_> = items.iter().collect();
        if k == "tasks" {
            entries.sort_by_key(|i| (p.on(&format!("done:{}", i.id)), &i.date))
        }
        if k == "calendar" {
            entries.sort_by_key(|i| (i.date < today().to_string(), &i.date))
        }
        if k == "attendance" {
            entries.truncate(100)
        }
        for i in entries {
            let box1 = bx(V, 6, if k == "attendance" { "row" } else { "sheet" });
            let l = h(7);
            if i.unread {
                l.append(&dot(4))
            }
            if k == "calendar" && i.exam() {
                l.append(&lab("Sprawdzian", "chip c2 small"))
            }
            let name = i.label();
            l.append(&cut(if name.is_empty() { title(k) } else { &name }, "bold"));
            l.append(&lab(&format!("{} {}", date(&i.date), i.start), "muted"));
            box1.append(&l);
            if !i.teacher.is_empty() {
                box1.append(&cut(&i.teacher, "muted"))
            }
            let full = if k == "messages" {
                get(&self.db, &format!("msg:{}", i.id)).ok().flatten()
            } else {
                None
            };
            let body = full.as_deref().unwrap_or(&i.body);
            if !body.is_empty() {
                let content = wrap(body, "");
                content.set_selectable(true);
                box1.append(&content)
            }
            if k == "messages" && full.is_none() && !self.demo {
                let u = self.clone();
                let mid = i.id.clone();
                box1.append(&btn(
                    "Pobierz całość i oznacz jako przeczytaną",
                    "solid",
                    move || {
                        let mut cmd = command(false, "--message");
                        cmd.arg(&mid);
                        u.worker(cmd, None, "Pobrano wiadomość")
                    },
                ))
            }
            if k == "tasks" {
                let key = format!("done:{}", i.id);
                if !p.on(&key) && !i.date.is_empty() && i.date < today().to_string() {
                    box1.append(&lab("Po terminie", "warning"))
                }
                self.toggle(&box1, p, &key, "Zrobione · lokalnie");
            }
            found.push((
                box1.downgrade(),
                format!("{} {} {} {}", name, i.teacher, body, i.date).to_lowercase(),
            ));
            b.append(&box1)
        }
        search.connect_search_changed(move |s| {
            let q = s.text().to_lowercase();
            for (w, t) in &found {
                if let Some(x) = w.upgrade() {
                    x.set_visible(t.contains(&q))
                }
            }
        });
        b
    }
    fn toggle(&self, b: &B, p: &Pref, k: &str, text: &str) {
        let check = gtk::CheckButton::with_label(text);
        check.set_active(p.on(k));
        let k = k.to_owned();
        let u = self.clone();
        check.connect_toggled(move |w| u.pref(&k, if w.is_active() { "1" } else { "0" }.into()));
        b.append(&check)
    }
    fn number(&self, b: &B, p: &Pref, k: &str, text: &str, bounds: (i32, i32), def: i64) {
        let (min, max) = bounds;
        let l = h(8);
        l.append(&cut(text, ""));
        let input = spin(min as f64, max as f64, 1., p.n(k, def) as f64);
        l.append(&input);
        let k = k.to_owned();
        let u = self.clone();
        input.connect_value_changed(move |w| {
            u.pref(&k, w.value_as_int().to_string());
            if matches!(k.as_str(), "font" | "glass" | "panels" | "radius" | "speed") {
                u.css()
            }
        });
        b.append(&l)
    }
    fn input(&self, b: &B, p: &Pref, k: &str, text: &str, def: &str) {
        let l = h(6);
        l.append(&cut(text, ""));
        let input = Entry::builder().text(p.s(k, def)).width_chars(12).build();
        l.append(&input);
        let key = k.to_owned();
        let u = self.clone();
        input.connect_changed(move |w| {
            u.pref(&key, w.text().to_string());
            if key.starts_with("tile:") {
                u.css()
            }
        });
        b.append(&l)
    }
    fn settings(&self, _d: &Data, p: &Pref) -> B {
        let b = v(12);
        b.append(&lab("Ustawienia", "hero"));
        b.append(&wrap(
            "Zmiany zapisują się automatycznie. Po zmianie układu otwórz ponownie Przegląd.",
            "muted",
        ));
        if !self.demo {
            b.append(&btn("Zaloguj ponownie", "solid", self.nav("login")));
            b.append(&lab("Synchronizacja", "head"));
            let options = [1, 2, 3, 4, 5, 6, 10, 12, 15, 20, 30, 60, 120];
            let interval = combo(
                &options
                    .iter()
                    .map(|n| format!("Co {n} min"))
                    .collect::<Vec<_>>(),
                options
                    .iter()
                    .position(|v| *v == p.n("interval", 10))
                    .unwrap_or(6),
            );
            let ui = self.clone();
            interval.connect_selected_notify(move |w| {
                if let Some(n) = options.get(w.selected() as usize) {
                    ui.pref("interval", n.to_string())
                }
            });
            b.append(&interval);
            let ui = self.clone();
            b.append(&btn("Włącz lub zaktualizuj timer", "solid", move || {
                let n = ui.p.borrow().n("interval", 10);
                let mut cmd = command(false, "--install-timer");
                cmd.arg(n.to_string());
                ui.worker(cmd, None, "Timer działa")
            }));
            let u = self.clone();
            b.append(&btn("Wyłącz timer", "solid", move || {
                let mut cmd = Command::new("systemctl");
                cmd.args(["--user", "disable", "--now", "nexus.timer"]);
                u.worker(cmd, None, "Timer wyłączony")
            }));
        }
        b.append(&lab("Powiadomienia", "head"));
        if !self.demo {
            let u = self.clone();
            b.append(&btn("Wyślij powiadomienie testowe", "solid", move || {
                u.worker(
                    command(false, "--test-notification"),
                    None,
                    "Zakończono test powiadomień",
                )
            }));
        }
        for (k, t) in [
            ("dnd", "Nie przeszkadzać"),
            ("show", "Pokaż prywatną treść w powiadomieniach"),
            ("sound", "Dźwięk powiadomień"),
            ("quiet", "Godziny ciszy"),
        ] {
            self.toggle(&b, p, k, t)
        }
        self.number(&b, p, "from", "Cisza od godziny", (0, 23), 22);
        self.number(&b, p, "to", "Cisza do godziny", (0, 23), 7);
        self.number(
            &b,
            p,
            "remind",
            "Przypomnienia · dni przed sprawdzianem",
            (0, 14),
            1,
        );
        let cats = v(8);
        for k in [
            "grades",
            "schedule",
            "calendar",
            "messages",
            "news",
            "notes",
            "tasks",
            "alarm",
            "Nowa ocena",
            "Poprawa",
            "Zmiana oceny",
            "Odwołana",
            "Zastępstwo",
        ] {
            self.toggle(
                &cats,
                p,
                &format!("mute:{k}"),
                if k == "alarm" {
                    "Przypomnienia"
                } else if title(k) == "NEXUS" {
                    k
                } else {
                    title(k)
                },
            )
        }
        let exp = gtk::Expander::new(Some("Wycisz wybrane kategorie"));
        exp.set_child(Some(&cats));
        b.append(&exp);
        b.append(&lab("Wygląd", "head"));
        for (k, t, min, max, base) in [
            ("glass", "Krycie szkła (%)", 20, 98, 65),
            ("panels", "Krycie paneli (%)", 0, 90, 24),
            ("font", "Czcionka (px)", 11, 19, 13),
            ("radius", "Zaokrąglenie (px)", 0, 32, 24),
            ("speed", "Animacje (ms) · 0 wyłącza", 0, 250, 170),
        ] {
            self.number(&b, p, k, t, (min, max), base)
        }
        self.input(&b, p, "photo", "Zdjęcie · pełna ścieżka lokalna", "");
        self.toggle(&b, p, "norail", "Ukryj panel aktywności");
        self.toggle(&b, p, "compact", "Tryb kompaktowy");
        let tiles = v(9);
        for (i, n) in [
            "Średnia",
            "Frekwencja",
            "Sprawdziany",
            "Oceny",
            "Wiadomości",
        ]
        .iter()
        .enumerate()
        {
            self.input(&tiles, p, &format!("tile:{i}"), n, COLORS[i]);
            self.number(
                &tiles,
                p,
                &format!("order:{i}"),
                "Pozycja",
                (0, 4),
                i as i64,
            );
            self.toggle(&tiles, p, &format!("hide:{i}"), "Ukryj ten kafelek")
        }
        let exp = gtk::Expander::new(Some("Kolory HEX i kolejność kafelków"));
        exp.set_child(Some(&tiles));
        b.append(&exp);
        b.append(&lab("Średnie", "head"));
        self.toggle(&b, p, "both", "Uwzględnij też oceny przed poprawą");
        self.toggle(
            &b,
            p,
            "arithmetic",
            "Użyj arytmetycznych średnich przedmiotów",
        );
        self.toggle(
            &b,
            p,
            "ignored",
            "Wliczaj też kategorie pomijane przez szkołę",
        );
        let rules = v(6);
        for x in "1 1+ 2- 2 2+ 3- 3 3+ 4- 4 4+ 5- 5 5+ 6- 6 nb".split_whitespace() {
            self.input(
                &rules,
                p,
                &format!("v:{x}"),
                x,
                &fmt(Pref::default().value(x)),
            )
        }
        let exp = gtk::Expander::new(Some("Wartości ocen 0–6 · wpisz x, aby pominąć"));
        exp.set_child(Some(&rules));
        b.append(&exp);
        if !self.demo {
            let erase = v(8);
            erase.append(&wrap(
                "Usuwa sesję, dane dziennika, notatki i ustawienia. Pliki CSV zostaną na dysku.",
                "warning",
            ));
            let u = self.clone();
            erase.append(&btn("Potwierdzam usunięcie danych", "danger", move || {
                u.worker(command(false, "--erase"), None, "erase")
            }));
            let exp = gtk::Expander::new(Some("Usuń dane lokalne i wyloguj"));
            exp.set_child(Some(&erase));
            b.append(&exp)
        }
        b
    }
}
fn main() -> glib::ExitCode {
    harden();
    glib::set_application_name("NEXUS");
    let args: Vec<_> = std::env::args().collect();
    let demo = args.iter().any(|a| a == "demo");
    let widget = args.iter().any(|a| a == "widget");
    let id = format!(
        "pl.nexus.Synergia{}{}",
        if demo { ".Demo" } else { "" },
        if widget { ".Widget" } else { "" }
    );
    glib::set_prgname(Some(&id));
    let app = gtk::Application::builder()
        .application_id(&id)
        .flags(gio::ApplicationFlags::HANDLES_COMMAND_LINE)
        .build();
    let state = RefCell::new(None::<Ui>);
    app.connect_command_line(move |app, cmd| {
        let k = cmd
            .arguments()
            .last()
            .and_then(|v| v.to_str())
            .unwrap_or("overview")
            .to_owned();
        if k == "quit" {
            app.quit();
            return glib::ExitCode::SUCCESS;
        }
        if let Some(ui) = state.borrow().as_ref() {
            if let Some(win) = ui.win.upgrade() {
                if k == "toggle" || widget {
                    win.close()
                } else {
                    ui.go(&k);
                    win.present()
                }
                return glib::ExitCode::SUCCESS;
            }
        }
        let conn = match db(demo) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("Baza: {e}");
                return glib::ExitCode::FAILURE;
            }
        };
        let w = ApplicationWindow::builder()
            .application(app)
            .title(if widget {
                "NEXUS · Widget"
            } else if demo {
                "NEXUS · DEMO"
            } else {
                "NEXUS"
            })
            .default_width(if widget { 320 } else { 1120 })
            .default_height(if widget { 180 } else { 720 })
            .decorated(false)
            .build();
        class(&w, "nexus");
        w.set_icon_name(Some("pl.nexus.Synergia"));
        let stack = gtk::Stack::new();
        stack.set_transition_type(gtk::StackTransitionType::Crossfade);
        stack.set_hhomogeneous(false);
        stack.set_vhomogeneous(false);
        w.set_child(Some(&stack));
        let css = gtk::CssProvider::new();
        gtk::style_context_add_provider_for_display(
            &gtk::prelude::WidgetExt::display(&w),
            &css,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
        let version = conn
            .query_row("PRAGMA data_version", [], |r| r.get(0))
            .unwrap_or_default();
        let ui = Ui(Rc::new(State {
            win: w.downgrade(),
            db: conn,
            d: RefCell::new(Data::default()),
            p: RefCell::new(Pref::default()),
            page: RefCell::new(if k == "toggle" { "overview".into() } else { k }),
            sub: RefCell::new(String::new()),
            sem: Cell::new(0),
            date: Cell::new(None),
            week: Cell::new(false),
            recent: Cell::new(false),
            demo,
            widget,
            css,
            busy: Cell::new(false),
            status: RefCell::new(String::new()),
            stack: stack.downgrade(),
            sim: RefCell::new(vec![]),
            version: Cell::new(version),
            previous: Cell::new(None),
        }));
        ui.reload();
        let grade_page = ui.page.borrow().as_str() == "grades";
        if grade_page {
            ui.go("grades");
        }
        w.present();
        let mut time = hm();
        let weak = Rc::downgrade(&ui.0);
        glib::timeout_add_seconds_local(5, move || {
            let Some(state) = weak.upgrade() else {
                return glib::ControlFlow::Break;
            };
            let ui = Ui(state);
            if ui.widget && !dir(ui.demo).join("local.db").exists() {
                if let Some(w) = ui.win.upgrade() {
                    w.close()
                }
                return glib::ControlFlow::Break;
            }
            if ui.win.upgrade().is_none() {
                return glib::ControlFlow::Break;
            }
            if ui.busy.get()
                || ui.page.borrow().as_str() == "login"
                || (!ui.widget && ui.d.borrow().time == 0)
            {
                return glib::ControlFlow::Continue;
            }
            let ver = ui
                .db
                .query_row("PRAGMA data_version", [], |r| r.get(0))
                .unwrap_or_default();
            if ver != ui.version.get()
                && !matches!(ui.page.borrow().as_str(), "settings" | "grades")
            {
                ui.version.set(ver);
                if ui.widget && !dir(ui.demo).join("local.db").exists() {
                    if let Some(w) = ui.win.upgrade() {
                        w.close()
                    }
                    return glib::ControlFlow::Break;
                }
                ui.status.borrow_mut().clear();
                ui.reload()
            } else if time != hm()
                && matches!(
                    ui.page.borrow().as_str(),
                    "overview" | "schedule" | "widget"
                )
            {
                time = hm();
                ui.render()
            }
            glib::ControlFlow::Continue
        });
        state.replace(Some(ui));
        glib::ExitCode::SUCCESS
    });
    app.run()
}

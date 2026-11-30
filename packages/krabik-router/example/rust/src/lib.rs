//! The krabik-router example: two tabs, each with its own stack, pages with
//! parameters, pages behind a sign-in, and deep links.
//!
//! - **Notes** tab: `/notes` lists notes, `/notes/:id` shows one and
//!   `/notes/:id/edit` edits it. Editing needs a signed-in user.
//! - **Settings** tab: `/settings`, and `/settings/account` with
//!   `/settings/account/profile`, which need a signed-in user.
//! - A guard shows `/splash` while the saved session loads and `/login` in
//!   place of a page that needs a user. After signing in, the page that was
//!   asked for shows again.
//! - `router-example://notes/2/edit` opens the editor with the note and the
//!   list behind it: `adb shell am start -a android.intent.action.VIEW -d
//!   router-example://notes/2/edit`, or `xcrun simctl openurl booted …`.
//!
//! `krabik run` builds and starts it.

mod theme;

use std::time::Duration;

use jni::EnvUnowned;
use jni::objects::JObject;
use krabik_router::{Router, Routes};
use krabik_ui_dsl::app::{App, Component, set_app_factory};
use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::navigation::{BottomNavItem, Navigation};
use krabik_ui_dsl::scaffold::{AppBar, Scaffold};
use krabik_ui_dsl::ui::{
    Button, Color, Column, Icon, ListTile, ScrollView, Text, TextField, TextRole, Theme, ThemeMode,
    Widget,
};
use krabik_ui_dsl::view;

/// Every page of the app, at its path.
#[derive(Clone, Debug, PartialEq, Routes)]
pub enum Page {
    /// Shown while the saved session loads.
    #[route("/splash", transition = None)]
    Splash,
    /// Shown in place of a page that needs a signed-in user.
    #[route("/login", transition = Fade)]
    Login,
    /// The first tab: every note.
    #[route("/notes")]
    Notes,
    /// One note.
    #[route("/notes/:id")]
    Note { id: u32 },
    /// The editor of one note; needs a user.
    #[route("/notes/:id/edit")]
    Edit { id: u32 },
    /// The second tab.
    #[route("/settings")]
    Settings,
    /// The user's account; needs a user, like everything under it.
    #[route("/settings/account")]
    Account,
    /// The user's profile.
    #[route("/settings/account/profile")]
    Profile,
}

/// Who is using the app.
#[derive(Clone, Debug, PartialEq)]
pub enum Auth {
    /// The saved session is still being read.
    Checking,
    /// Nobody is signed in.
    SignedOut,
    /// Signed in, with the user's name.
    SignedIn(String),
}

/// A note.
#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    pub id: u32,
    pub title: String,
    pub body: String,
}

/// Everything the user can do in the app.
#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    /// A tab of the bottom navigation was picked.
    Tab(usize),
    /// Open a page on top of the current one.
    Open(Page),
    /// The system back action, or the back arrow.
    Back,
    /// The app was opened with a link to a page.
    Link(Page),
    /// The saved session was read: the user's name, if one was saved.
    SessionLoaded(Option<String>),
    SignIn,
    SignedIn(String),
    SignOut,
    /// The editor's text changed.
    Draft(u32, String),
    /// Keep the editor's text and close it.
    Save(u32),
}

/// The state of the app.
pub struct RouterExample {
    router: Router<Page>,
    auth: Auth,
    /// A sign-in is on its way.
    signing_in: bool,
    notes: Vec<Note>,
    /// The editor's text, for the note it belongs to.
    draft: Option<(u32, String)>,
}

/// How long the pretend network takes.
const NETWORK: Duration = Duration::from_millis(800);

impl RouterExample {
    pub fn new() -> Self {
        let note = |id: u32, title: &str, body: &str| Note {
            id,
            title: title.to_owned(),
            body: body.to_owned(),
        };
        Self {
            router: Router::tabs([Page::Notes, Page::Settings]),
            auth: Auth::Checking,
            signing_in: false,
            notes: vec![
                note(1, "Groceries", "Milk, bread, coffee."),
                note(2, "Ideas", "A router for krabik."),
                note(3, "Travel", "Book the train to Kraków."),
            ],
            draft: None,
        }
    }

    /// Registers the app with the framework. The hosts call this at startup.
    pub fn install() {
        set_app_factory(Self::new);
    }

    fn note(&self, id: u32) -> Option<&Note> {
        self.notes.iter().find(|note| note.id == id)
    }

    /// The page to show instead of `page`, or `None` to show it. It reads
    /// only the state, so signing in or out changes what is shown at once.
    fn guard(&self, page: &Page) -> Option<Page> {
        let needs_user = page.is_under(&Page::Account) || matches!(page, Page::Edit { .. });
        match (&self.auth, page) {
            (Auth::Checking, _) => Some(Page::Splash),
            (Auth::SignedOut, _) if needs_user => Some(Page::Login),
            (Auth::SignedIn(_), Page::Login | Page::Splash) => Some(Page::Notes),
            (Auth::SignedOut, Page::Splash) => Some(Page::Notes),
            _ => None,
        }
    }

    /// The screen of one page.
    fn page(&self, page: &Page) -> Option<Widget<Msg>> {
        let title = match page {
            Page::Splash => return Some(splash()),
            Page::Login => "Sign in",
            Page::Notes => "Notes",
            Page::Note { id } => self.note(*id)?.title.as_str(),
            Page::Edit { id } => {
                // Like the note page, an editor needs its note.
                self.note(*id)?;
                "Edit"
            }
            Page::Settings => "Settings",
            Page::Account => "Account",
            Page::Profile => "Profile",
        };
        let body = view! {
            ScrollView {
                Column(padding: 16, spacing: 12) {
                    match page {
                        Page::Splash => {}
                        Page::Login => {
                            Text("This page needs a signed-in user.", style: TextRole::TitleMedium)
                            hint("After signing in, the page you asked for opens by itself.")
                            if self.signing_in {
                                Text("Signing in…")
                            } else {
                                Button::filled("Sign in", on_click: Msg::SignIn)
                            }
                        }
                        Page::Notes => {
                            for note in &self.notes {
                                ListTile(
                                    note.title.clone(),
                                    subtitle: note.body.clone(),
                                    on_tap: Msg::Open(Page::Note { id: note.id }),
                                )
                            }
                            hint("Open router-example://notes/2/edit to come straight to an editor.")
                        }
                        Page::Note { id } => {
                            let note = self.note(*id)?;
                            Text(note.body.clone())
                            hint(&format!("This page is at {}.", page.path()))
                            Button::outlined("Edit", on_click: Msg::Open(Page::Edit { id: note.id }))
                        }
                        Page::Edit { id } => {
                            let id = *id;
                            let text = match &self.draft {
                                Some((draft_id, text)) if *draft_id == id => text.clone(),
                                _ => self.note(id)?.body.clone(),
                            };
                            TextField(
                                text,
                                on_change: move |text| Msg::Draft(id, text),
                                .fill_width,
                                accessibility_label: "Note text",
                            )
                            Button::filled("Save", on_click: Msg::Save(id))
                        }
                        Page::Settings => {
                            Text(match &self.auth {
                                Auth::SignedIn(name) => format!("Signed in as {name}"),
                                _ => "Signed out".to_owned(),
                            })
                            Button::outlined("Account", on_click: Msg::Open(Page::Account))
                            if matches!(self.auth, Auth::SignedIn(_)) {
                                Button::outlined("Sign out", on_click: Msg::SignOut)
                            }
                        }
                        Page::Account => {
                            hint("Every page under /settings/account needs a signed-in user.")
                            Button::outlined("Profile", on_click: Msg::Open(Page::Profile))
                        }
                        Page::Profile => {
                            let name = match &self.auth {
                                Auth::SignedIn(name) => name.clone(),
                                _ => String::new(),
                            };
                            Text(name, style: TextRole::HeadlineSmall)
                            Button::outlined("Sign out", on_click: Msg::SignOut)
                        }
                    }
                }
            }
        };
        let scaffold = Scaffold::new().app_bar(AppBar::new(title)).body(body);
        // Every page of a tab shows the tabs; the login page does not.
        let scaffold = if *page == Page::Login {
            scaffold
        } else {
            scaffold.bottom_navigation(
                self.router
                    .bottom_navigation([
                        BottomNavItem::new(
                            "Notes",
                            Icon::new().drawable("ic_home").sf("note.text"),
                        ),
                        BottomNavItem::new(
                            "Settings",
                            Icon::new().drawable("ic_settings").sf("gearshape.fill"),
                        ),
                    ])
                    .on_select(Msg::Tab),
            )
        };
        Some(scaffold.into())
    }
}

impl Default for RouterExample {
    fn default() -> Self {
        Self::new()
    }
}

/// The page shown while the saved session loads.
fn splash() -> Widget<Msg> {
    view! {
        Scaffold {
            Column(padding: 24) {
                Text("Loading…", style: TextRole::HeadlineSmall)
            }
        }
    }
}

/// A line of secondary text.
fn hint(text: &str) -> Widget<Msg> {
    Text::new(text)
        .style(TextRole::BodySmall)
        .color(Color::ON_SURFACE_VARIANT)
        .into()
}

impl Component for RouterExample {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) -> Command<Msg> {
        match msg {
            Msg::Tab(index) => self.router.select_tab(index),
            Msg::Open(page) => self.router.push(page),
            Msg::Back => {
                self.router.pop();
            }
            Msg::Link(page) => self.router.go(page),
            Msg::SessionLoaded(user) => {
                self.auth = user.map_or(Auth::SignedOut, Auth::SignedIn);
            }
            Msg::SignIn => {
                self.signing_in = true;
                return Command::perform(|| {
                    std::thread::sleep(NETWORK);
                    Msg::SignedIn("Ada".to_owned())
                });
            }
            Msg::SignedIn(name) => {
                self.signing_in = false;
                self.auth = Auth::SignedIn(name);
            }
            Msg::SignOut => {
                self.auth = Auth::SignedOut;
                // Back must not lead to the last user's pages.
                self.router.reset(Page::Settings);
            }
            Msg::Draft(id, text) => self.draft = Some((id, text)),
            Msg::Save(id) => {
                if let Some((draft_id, text)) = self.draft.take()
                    && draft_id == id
                    && let Some(note) = self.notes.iter_mut().find(|note| note.id == id)
                {
                    note.body = text;
                }
                self.router.pop();
            }
        }
        Command::none()
    }

    fn view(&self) -> Widget<Msg> {
        // Not shown: the router's stack is.
        splash()
    }
}

impl App for RouterExample {
    /// Reads the saved session, which a real app would keep in secure
    /// storage. Nobody is saved here, so the app starts signed out.
    fn init(&mut self) -> Command<Msg> {
        Command::perform(|| {
            std::thread::sleep(NETWORK);
            Msg::SessionLoaded(None)
        })
    }

    fn navigation(&self) -> Option<Navigation<Msg>> {
        Some(
            self.router
                .navigation(|page| self.guard(page))
                .on_back(Msg::Back),
        )
    }

    fn screen(&self, key: &str) -> Option<Widget<Msg>> {
        self.page(&self.router.page(key)?)
    }

    fn open_url(&self, url: &str) -> Option<Msg> {
        Page::from_url(url).map(Msg::Link)
    }

    fn theme(&self) -> Theme {
        Theme::new(theme::LIGHT, theme::DARK)
            .typography(theme::TYPOGRAPHY)
            .mode(ThemeMode::System)
    }
}

// Lets `krabik watch` hand a rebuilt library to the running app.
krabik_ui_dsl::hot_reload!(RouterExample);

/// Called by the iOS host before it creates the root view.
#[unsafe(no_mangle)]
pub extern "C" fn router_example_install() {
    RouterExample::install();
}

/// Called by the Android host before it creates the root view.
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_krabik_router_1example_AppBridge_install<'caller>(
    _env: EnvUnowned<'caller>,
    _this: JObject<'caller>,
) {
    RouterExample::install();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The paths shown, after the guard.
    fn shown(app: &RouterExample) -> Vec<String> {
        app.navigation()
            .unwrap()
            .routes
            .into_iter()
            .map(|route| route.key)
            .collect()
    }

    fn signed_out() -> RouterExample {
        let mut app = RouterExample::new();
        let _ = app.update(Msg::SessionLoaded(None));
        app
    }

    #[test]
    fn a_splash_shows_until_the_session_is_read() {
        let mut app = RouterExample::new();
        assert_eq!(shown(&app), ["/splash"]);
        let _ = app.update(Msg::SessionLoaded(Some("Ada".into())));
        assert_eq!(shown(&app), ["/notes"]);
    }

    #[test]
    fn a_note_opens_on_top_of_the_list_and_back_leaves_it() {
        let mut app = signed_out();
        let _ = app.update(Msg::Open(Page::Note { id: 2 }));
        assert_eq!(shown(&app), ["/notes", "/notes/2"]);
        let _ = app.update(Msg::Back);
        assert_eq!(shown(&app), ["/notes"]);
    }

    #[test]
    fn each_tab_keeps_its_pages() {
        let mut app = signed_out();
        let _ = app.update(Msg::Open(Page::Note { id: 1 }));
        let _ = app.update(Msg::Tab(1));
        assert_eq!(shown(&app), ["/settings"]);
        let _ = app.update(Msg::Tab(0));
        assert_eq!(shown(&app), ["/notes", "/notes/1"]);
    }

    #[test]
    fn signing_in_shows_the_page_that_was_asked_for() {
        let mut app = signed_out();
        let _ = app.update(Msg::Tab(1));
        let _ = app.update(Msg::Open(Page::Account));
        assert_eq!(shown(&app), ["/settings", "/login"]);

        let _ = app.update(Msg::SignIn);
        let _ = app.update(Msg::SignedIn("Ada".into()));
        assert_eq!(shown(&app), ["/settings", "/settings/account"]);
    }

    #[test]
    fn a_deep_link_to_the_editor_waits_for_the_sign_in() {
        let mut app = signed_out();
        let link = app.open_url("router-example://notes/2/edit").unwrap();
        let _ = app.update(link);
        assert_eq!(shown(&app), ["/notes", "/notes/2", "/login"]);
        let _ = app.update(Msg::SignedIn("Ada".into()));
        assert_eq!(shown(&app), ["/notes", "/notes/2", "/notes/2/edit"]);
        assert!(app.screen("/notes/2/edit").is_some());
    }

    #[test]
    fn signing_out_forgets_the_account_pages() {
        let mut app = signed_out();
        let _ = app.update(Msg::SignedIn("Ada".into()));
        let _ = app.update(Msg::Tab(1));
        let _ = app.update(Msg::Open(Page::Account));
        let _ = app.update(Msg::Open(Page::Profile));
        let _ = app.update(Msg::SignOut);
        assert_eq!(shown(&app), ["/settings"]);
        // Signing in again does not bring them back.
        let _ = app.update(Msg::SignedIn("Ada".into()));
        assert_eq!(shown(&app), ["/settings"]);
    }

    #[test]
    fn the_editor_saves_its_text() {
        let mut app = signed_out();
        let _ = app.update(Msg::SignedIn("Ada".into()));
        let _ = app.update(Msg::Link(Page::Edit { id: 3 }));
        let _ = app.update(Msg::Draft(3, "Book the night train.".into()));
        let _ = app.update(Msg::Save(3));
        assert_eq!(app.note(3).unwrap().body, "Book the night train.");
        assert_eq!(shown(&app), ["/notes", "/notes/3"]);
    }
}

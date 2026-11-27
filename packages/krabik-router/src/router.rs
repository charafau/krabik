//! The [`Router`]: the pages the user opened, as the app's state.

use krabik_ui_dsl::navigation::{
    BottomNavItem, BottomNavigation, Navigation, Route, ScreenTransition,
};

use crate::Routes;

/// How many redirects one page may go through before the router stops and
/// reports a loop.
pub const MAX_REDIRECTS: usize = 8;

/// One tab: the page it starts at and the pages opened in it.
#[derive(Clone, Debug, PartialEq)]
struct Tab<R> {
    /// The page the tab shows at its bottom; [`Router::select_tab`] on the
    /// active tab goes back to it.
    root: R,
    /// The pages, the root first and the page on screen last.
    stack: Vec<R>,
}

/// The pages the user opened, kept in the app's state.
///
/// [`Router::navigation`] turns them into the native screen stack in
/// `App::navigation`, and [`Router::page`] reads a screen's key back as a
/// page in `App::screen`. A router has one stack, or one per tab with
/// [`Router::tabs`].
///
/// What the router holds is what the user asked for. A guard passed to
/// [`Router::navigation`] decides what is shown: a page that needs a
/// signed-in user can show the login page instead, and shows itself again
/// once the user signed in.
#[derive(Clone, Debug, PartialEq)]
pub struct Router<R> {
    tabs: Vec<Tab<R>>,
    /// The tab on screen.
    active: usize,
    /// Whether the router was made with [`Router::tabs`].
    tabbed: bool,
    /// The last change was a switch of tabs, which is shown without
    /// animation.
    switched: bool,
}

impl<R: Routes> Router<R> {
    /// A router with one stack, starting at `page` with the pages above it
    /// (see [`Routes::chain`]).
    pub fn new(page: R) -> Self {
        let stack = page.chain();
        Self {
            tabs: vec![Tab {
                root: stack[0].clone(),
                stack,
            }],
            active: 0,
            tabbed: false,
            switched: false,
        }
    }

    /// A router with a stack per tab, each starting at its root; the first
    /// tab is on screen. Like go_router's `StatefulShellRoute`: each tab
    /// keeps the pages opened in it while another tab is shown.
    ///
    /// # Panics
    ///
    /// When `roots` is empty.
    pub fn tabs(roots: impl IntoIterator<Item = R>) -> Self {
        let tabs: Vec<Tab<R>> = roots
            .into_iter()
            .map(|root| Tab {
                stack: vec![root.clone()],
                root,
            })
            .collect();
        assert!(!tabs.is_empty(), "Router::tabs needs at least one tab");
        Self {
            tabs,
            active: 0,
            tabbed: true,
            switched: false,
        }
    }

    fn tab_mut(&mut self) -> &mut Tab<R> {
        &mut self.tabs[self.active]
    }

    /// The pages of the tab on screen, its root first.
    pub fn stack(&self) -> &[R] {
        &self.tabs[self.active].stack
    }

    /// The page on top: the one the user is looking at, before guards.
    pub fn current(&self) -> &R {
        self.stack().last().expect("a stack is never empty")
    }

    /// Opens `page` on top of the current one. Opening the page that is
    /// already on top does nothing: a page is on the stack once.
    pub fn push(&mut self, page: R) {
        self.switched = false;
        let stack = &mut self.tab_mut().stack;
        if stack.last() != Some(&page) {
            stack.push(page);
        }
    }

    /// Leaves the page on top. Returns `false`, and does nothing, on the
    /// first page of the stack.
    pub fn pop(&mut self) -> bool {
        self.switched = false;
        let stack = &mut self.tab_mut().stack;
        if stack.len() > 1 {
            stack.pop();
            true
        } else {
            false
        }
    }

    /// Shows `page` in place of the page on top.
    pub fn replace(&mut self, page: R) {
        self.switched = false;
        let stack = &mut self.tab_mut().stack;
        stack.pop();
        if !stack.contains(&page) {
            stack.push(page);
        }
        if stack.is_empty() {
            let root = self.tabs[self.active].root.clone();
            self.tab_mut().stack.push(root);
        }
    }

    /// Shows `page` with the pages above it behind it, like go_router's
    /// `go`: after `go(Note { id: 2 })` back leads to `/notes`, then `/`.
    ///
    /// With tabs, the tab whose root is above `page` is shown, the deepest
    /// one when several are; a page under no tab opens in the tab on screen.
    /// This is what a deep link uses.
    pub fn go(&mut self, page: R) {
        let chain = page.chain();
        if !self.tabbed {
            self.switched = false;
            self.tabs[0].stack = chain;
            return;
        }
        let found = self
            .tabs
            .iter()
            .enumerate()
            .filter_map(|(index, tab)| {
                chain
                    .iter()
                    .position(|above| *above == tab.root)
                    .map(|depth| (index, depth))
            })
            .max_by_key(|&(_, depth)| depth);
        match found {
            Some((index, depth)) => {
                self.switched = index != self.active;
                self.active = index;
                self.tabs[index].stack = chain[depth..].to_vec();
            }
            None => {
                self.switched = false;
                let tab = self.tab_mut();
                tab.stack = vec![tab.root.clone()];
                if page != tab.root {
                    tab.stack.push(page);
                }
            }
        }
    }

    /// Goes to the page at `path` (see [`Router::go`]). Returns `false`,
    /// and changes nothing, when no route matches the path.
    pub fn go_path(&mut self, path: &str) -> bool {
        match R::parse(path) {
            Some(page) => {
                self.go(page);
                true
            }
            None => false,
        }
    }

    /// Forgets every page opened in every tab, then goes to `page`. For a
    /// sign-out: back must not lead to the previous user's pages, and
    /// signing in again must not bring them back.
    pub fn reset(&mut self, page: R) {
        for tab in &mut self.tabs {
            tab.stack = vec![tab.root.clone()];
        }
        self.go(page);
    }

    /// The tab on screen.
    pub fn tab(&self) -> usize {
        self.active
    }

    /// Shows tab `index` with the pages opened in it. Selecting the tab on
    /// screen goes back to its root, as native tab bars do. An index past
    /// the last tab is ignored.
    pub fn select_tab(&mut self, index: usize) {
        if index >= self.tabs.len() {
            return;
        }
        if index == self.active {
            self.switched = false;
            let tab = self.tab_mut();
            tab.stack.truncate(1);
        } else {
            self.switched = true;
            self.active = index;
        }
    }

    /// A native bottom navigation bar for the tabs, with the tab on screen
    /// selected. Add `.on_select(Msg::Tab)` and send the index to
    /// [`Router::select_tab`].
    pub fn bottom_navigation<M>(
        &self,
        items: impl IntoIterator<Item = BottomNavItem>,
    ) -> BottomNavigation<M> {
        BottomNavigation::new(items).selected(self.active)
    }

    /// The page a screen key stands for: the keys of
    /// [`Router::navigation`] are the pages' paths.
    pub fn page(&self, key: &str) -> Option<R> {
        R::parse(key)
    }

    /// The native screen stack for `App::navigation`, with every page
    /// passed through `guard`.
    ///
    /// `guard` returns the page to show instead of a page, or `None` to show
    /// it. It reads the app's own state, so it is the place for
    /// authentication:
    ///
    /// ```ignore
    /// self.router.navigation(|page| match (&self.user, page) {
    ///     (None, p) if p.is_under(&Page::Account) => Some(Page::Login),
    ///     (Some(_), Page::Login) => Some(Page::Home),
    ///     _ => None,
    /// })
    /// ```
    ///
    /// A redirected page is shown as its replacement, and the pages above
    /// it are hidden until the guard lets it through. A replacement is
    /// guarded too, up to [`MAX_REDIRECTS`] times; a longer chain is a loop,
    /// reported with `krabik_ui_dsl::log::error`, and shows its last page.
    pub fn navigation<M>(&self, guard: impl Fn(&R) -> Option<R>) -> Navigation<M> {
        let mut shown: Vec<R> = Vec::new();
        for page in self.stack() {
            let (target, redirected) = follow(page, &guard);
            if shown.contains(&target) {
                break;
            }
            shown.push(target);
            if redirected {
                break;
            }
        }
        let routes = shown.iter().map(|page| {
            let transition = if self.switched {
                // A tab switch replaces the whole stack at once.
                ScreenTransition::None
            } else {
                page.transition()
            };
            Route::new(page.path()).transition(transition)
        });
        Navigation::new(routes)
    }
}

/// The page `guard` shows for `page`, and whether that is another page.
fn follow<R: Routes>(page: &R, guard: &impl Fn(&R) -> Option<R>) -> (R, bool) {
    let mut path = vec![page.clone()];
    for _ in 0..MAX_REDIRECTS {
        let current = path.last().expect("not empty");
        match guard(current) {
            Some(next) if next != *current => path.push(next),
            _ => {
                let target = path.pop().expect("not empty");
                return (target, !path.is_empty());
            }
        }
    }
    let trail: Vec<String> = path.iter().map(Routes::path).collect();
    krabik_ui_dsl::log::error(&format!("redirect loop: {}", trail.join(" -> ")));
    let target = path.pop().expect("not empty");
    (target, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Routes;

    #[derive(Clone, Debug, PartialEq, Routes)]
    enum Page {
        #[route("/")]
        Home,
        #[route("/notes")]
        Notes,
        #[route("/notes/new", transition = Fade)]
        NewNote,
        #[route("/notes/:id")]
        Note { id: u32 },
        #[route("/notes/:id/edit")]
        Edit { id: u32 },
        #[route("/tags/:name")]
        Tag { name: String },
        #[route("/settings")]
        Settings,
        #[route("/account")]
        Account,
        #[route("/account/billing")]
        Billing,
        #[route("/login")]
        Login,
        #[route("/a")]
        A,
        #[route("/b")]
        B,
    }

    fn keys<M>(navigation: &Navigation<M>) -> Vec<&str> {
        navigation
            .routes
            .iter()
            .map(|route| route.key.as_str())
            .collect()
    }

    fn open(_: &Page) -> Option<Page> {
        None
    }

    #[test]
    fn paths_parse_and_write_back() {
        let pages = [
            Page::Home,
            Page::Notes,
            Page::NewNote,
            Page::Note { id: 7 },
            Page::Edit { id: 7 },
            Page::Tag {
                name: "rust lang/2".into(),
            },
        ];
        for page in pages {
            assert_eq!(Page::parse(&page.path()), Some(page.clone()), "{page:?}");
        }
        assert_eq!(Page::Note { id: 7 }.path(), "/notes/7");
        assert_eq!(Page::Tag { name: "a b".into() }.path(), "/tags/a%20b");
        assert_eq!(Page::parse("/notes/7/?x=1"), Some(Page::Note { id: 7 }));
        // A fixed segment wins over a parameter.
        assert_eq!(Page::parse("/notes/new"), Some(Page::NewNote));
        // A parameter that does not read as its type matches nothing.
        assert_eq!(Page::parse("/notes/seven"), None);
        assert_eq!(Page::parse("/nowhere"), None);
        assert_eq!(Page::NewNote.transition(), ScreenTransition::Fade);
        assert_eq!(Page::Notes.transition(), ScreenTransition::Slide);
    }

    #[test]
    fn a_page_knows_the_pages_above_it() {
        assert_eq!(
            Page::Edit { id: 2 }.chain(),
            [
                Page::Home,
                Page::Notes,
                Page::Note { id: 2 },
                Page::Edit { id: 2 }
            ]
        );
        assert_eq!(Page::Home.parent(), None);
        // `/tags` is no route, so `/tags/x` is right under `/`.
        assert_eq!(Page::Tag { name: "x".into() }.parent(), Some(Page::Home));
        assert!(Page::Billing.is_under(&Page::Account));
        assert!(Page::Account.is_under(&Page::Account));
        assert!(!Page::Login.is_under(&Page::Account));
    }

    #[test]
    fn a_url_opens_its_page() {
        assert_eq!(Page::from_url("demo://notes/2"), Some(Page::Note { id: 2 }));
        assert_eq!(
            Page::from_url("https://example.com/notes/2/edit"),
            Some(Page::Edit { id: 2 })
        );
        assert_eq!(Page::from_url("demo://"), Some(Page::Home));
        assert_eq!(Page::from_url("demo://nowhere"), None);
    }

    #[test]
    fn push_pop_replace_and_go() {
        let mut router = Router::new(Page::Home);
        router.push(Page::Notes);
        router.push(Page::Notes);
        assert_eq!(router.stack(), [Page::Home, Page::Notes]);

        router.replace(Page::Settings);
        assert_eq!(router.stack(), [Page::Home, Page::Settings]);

        assert!(router.pop());
        assert!(!router.pop());
        assert_eq!(router.current(), &Page::Home);

        router.go(Page::Edit { id: 3 });
        assert_eq!(
            router.stack(),
            [
                Page::Home,
                Page::Notes,
                Page::Note { id: 3 },
                Page::Edit { id: 3 }
            ]
        );
        assert!(router.go_path("/settings"));
        assert_eq!(router.stack(), [Page::Home, Page::Settings]);
        assert!(!router.go_path("/nowhere"));
        assert_eq!(router.current(), &Page::Settings);
    }

    #[test]
    fn the_stack_becomes_native_routes_keyed_by_path() {
        let mut router = Router::new(Page::Home);
        router.push(Page::Notes);
        router.push(Page::NewNote);
        let navigation: Navigation = router.navigation(open);
        assert_eq!(keys(&navigation), ["/", "/notes", "/notes/new"]);
        assert_eq!(navigation.routes[2].transition, ScreenTransition::Fade);
        assert_eq!(router.page("/notes/new"), Some(Page::NewNote));
    }

    /// Signed in or not, as an app keeps it.
    fn guard(signed_in: bool) -> impl Fn(&Page) -> Option<Page> {
        move |page| match page {
            p if !signed_in && (p.is_under(&Page::Account) || matches!(p, Page::Edit { .. })) => {
                Some(Page::Login)
            }
            Page::Login if signed_in => Some(Page::Home),
            _ => None,
        }
    }

    #[test]
    fn a_guarded_page_shows_the_login_and_comes_back_after_it() {
        let mut router = Router::new(Page::Home);
        router.push(Page::Account);
        router.push(Page::Billing);

        // Signed out: the login page instead, and nothing above it.
        let navigation: Navigation = router.navigation(guard(false));
        assert_eq!(keys(&navigation), ["/", "/login"]);
        assert_eq!(router.page("/login"), Some(Page::Login));

        // Signed in: the pages that were asked for, nothing to remember.
        let navigation: Navigation = router.navigation(guard(true));
        assert_eq!(keys(&navigation), ["/", "/account", "/account/billing"]);

        // Back on the login page leaves the guarded pages one by one.
        assert!(router.pop());
        let navigation: Navigation = router.navigation(guard(false));
        assert_eq!(keys(&navigation), ["/", "/login"]);
        assert!(router.pop());
        let navigation: Navigation = router.navigation(guard(false));
        assert_eq!(keys(&navigation), ["/"]);
    }

    #[test]
    fn a_deep_link_to_a_protected_page_shows_it_after_the_login() {
        let mut router = Router::new(Page::Home);
        router.go(Page::from_url("demo://notes/4/edit").unwrap());
        let navigation: Navigation = router.navigation(guard(false));
        assert_eq!(keys(&navigation), ["/", "/notes", "/notes/4", "/login"]);
        let navigation: Navigation = router.navigation(guard(true));
        assert_eq!(
            keys(&navigation),
            ["/", "/notes", "/notes/4", "/notes/4/edit"]
        );
    }

    #[test]
    fn a_reset_forgets_the_pages_of_the_last_user() {
        let mut router = Router::tabs([Page::Notes, Page::Settings]);
        router.push(Page::Note { id: 1 });
        router.select_tab(1);
        router.push(Page::Account);
        router.reset(Page::Notes);
        assert_eq!(router.tab(), 0);
        assert_eq!(router.stack(), [Page::Notes]);
        router.select_tab(1);
        assert_eq!(router.stack(), [Page::Settings]);
    }

    #[test]
    fn a_redirect_loop_stops() {
        let mut router = Router::new(Page::Home);
        router.push(Page::A);
        let looping = |page: &Page| match page {
            Page::A => Some(Page::B),
            Page::B => Some(Page::A),
            _ => None,
        };
        let navigation: Navigation = router.navigation(looping);
        assert_eq!(navigation.routes.len(), 2);
        assert_eq!(navigation.routes[0].key, "/");
    }

    #[test]
    fn a_redirect_to_a_page_already_shown_ends_the_stack_there() {
        let mut router = Router::new(Page::Home);
        router.push(Page::Login);
        let navigation: Navigation = router.navigation(guard(true));
        assert_eq!(keys(&navigation), ["/"]);
    }

    #[test]
    fn each_tab_keeps_its_own_stack() {
        let mut router = Router::tabs([Page::Notes, Page::Settings]);
        router.push(Page::Note { id: 1 });
        router.select_tab(1);
        router.push(Page::Account);
        assert_eq!(router.stack(), [Page::Settings, Page::Account]);

        router.select_tab(0);
        assert_eq!(router.stack(), [Page::Notes, Page::Note { id: 1 }]);
        // A switch is shown at once.
        let navigation: Navigation = router.navigation(open);
        assert!(
            navigation
                .routes
                .iter()
                .all(|route| route.transition == ScreenTransition::None)
        );
        // The next push animates.
        router.push(Page::Edit { id: 1 });
        let navigation: Navigation = router.navigation(open);
        assert_eq!(
            navigation.routes.last().unwrap().transition,
            ScreenTransition::Slide
        );

        // Selecting the tab on screen goes back to its root.
        router.select_tab(0);
        assert_eq!(router.stack(), [Page::Notes]);
        router.select_tab(9);
        assert_eq!(router.tab(), 0);

        let bar: BottomNavigation = router.bottom_navigation([]);
        assert_eq!(bar.selected, 0);
    }

    #[test]
    fn go_opens_the_tab_a_page_belongs_to() {
        let mut router = Router::tabs([Page::Notes, Page::Settings]);
        router.go(Page::Edit { id: 5 });
        assert_eq!(router.tab(), 0);
        assert_eq!(
            router.stack(),
            [Page::Notes, Page::Note { id: 5 }, Page::Edit { id: 5 }]
        );

        // `/account` is under no tab: it opens in the tab on screen.
        router.go(Page::Account);
        assert_eq!(router.stack(), [Page::Notes, Page::Account]);

        router.go(Page::Settings);
        assert_eq!(router.tab(), 1);
        assert_eq!(router.stack(), [Page::Settings]);
    }
}

import QuartzCore
import UIKit

/// Owns the native chrome of one session: the navigation stack and bar, the
/// tab bar, the floating action button, the drawer, the snackbar, the system
/// alert and the sheet.
///
/// Rust is the source of truth. After an application state change it calls
/// the `krabik…` methods below. Nothing here changes what is shown on its own;
/// user input is reported to Rust, which decides.
/// The application's theme, as Rust's `App::theme` returns it, for the native
/// chrome. Rust sends a light and a dark ARGB value per role, in the order of
/// `CHROME_ROLES` in `rust/src/theme.rs`; the indexes below must match it.
/// Each colour is dynamic, so a switch between light and dark needs nothing
/// from Rust. Until Rust sends a theme the system colours stay.
enum KrabikTheme {
    static let primary = 0
    static let onPrimary = 1
    static let primaryContainer = 2
    static let onPrimaryContainer = 3
    static let secondaryContainer = 4
    static let surface = 5
    static let onSurface = 6
    static let onSurfaceVariant = 7
    static let background = 8
    static let outline = 9
    static let surfaceContainer = 10
    static let surfaceContainerHighest = 11
    static let roles = 12

    /// One dynamic colour per role, or nil while the system colours apply.
    private(set) static var colors: [UIColor]?

    /// Stores the colours Rust sent; an array of the wrong size is ignored.
    static func set(_ values: [Int32]) {
        guard values.count == roles * 2 else { return }
        colors = (0..<roles).map { role in
            let light = argb(values[role * 2])
            let dark = argb(values[role * 2 + 1])
            return UIColor { traits in traits.userInterfaceStyle == .dark ? dark : light }
        }
    }

    /// The colour of `role`, or nil before Rust sent a theme.
    static func color(_ role: Int) -> UIColor? {
        colors?[role]
    }

    private static func argb(_ value: Int32) -> UIColor {
        let bits = UInt32(bitPattern: value)
        return UIColor(
            red: CGFloat((bits >> 16) & 0xFF) / 255,
            green: CGFloat((bits >> 8) & 0xFF) / 255,
            blue: CGFloat(bits & 0xFF) / 255,
            alpha: CGFloat((bits >> 24) & 0xFF) / 255
        )
    }
}

final class KrabikHostController: UIViewController {
    private var session: UInt64 = 0
    private var mainHost: RustHostView!
    private var navigation: UINavigationController!
    private let tabBar = UITabBar()
    private var tabLabels: [String] = []
    /// The height the sheet's content needs, in points.
    private var sheetContentHeight: CGFloat = 0
    /// How many pushed screens Rust believes are on the stack.
    private var expectedScreens = 0
    /// The screens Rust asked for this turn, not shown yet; see `setStack`.
    private var pendingStack: [UIViewController]?
    /// The transition the last change asked for: 0 slide, 1 fade, 2 none.
    private var pendingTransition = 0
    /// A `flushStack` is on its way.
    private var stackFlushScheduled = false
    /// Whether Rust handles the back action right now.
    private var backEnabled = false
    /// The appearance the application chose; unspecified follows the device.
    private var chosenAppearance: UIUserInterfaceStyle = .unspecified
    private var tabIcons: [String] = []
    private weak var alert: UIAlertController?
    private weak var sheet: UIViewController?
    /// The sheet host waiting for its deferred presentation, if any.
    private var pendingSheet: Int64?

    /// The floating action button, a filled capsule above the bottom corner.
    private let fab = UIButton(configuration: .filled())
    private var fabAboveTabBar: NSLayoutConstraint!
    private var fabAboveSafeArea: NSLayoutConstraint!
    private var snackbar: KrabikSnackbarView?
    private var snackbarTimer: Timer?
    private let drawer = KrabikDrawerView()
    private var drawerPresent = false

    /// The controller on screen, which URLs are handed to.
    private static weak var current: KrabikHostController?
    /// A URL that arrived before the session existed, such as the one that
    /// started the app.
    private static var pendingURL: URL?

    /// Hands `url` to the Rust application now, or once the session exists.
    static func open(_ url: URL) {
        if let controller = current, controller.session != 0 {
            krabik_ios_open_url(controller.session, url.absoluteString)
        } else {
            pendingURL = url
        }
    }

    deinit {
        NotificationCenter.default.removeObserver(self)
        // Releases the Rust session and every native view it created.
        if session != 0 {
            krabik_ios_destroy(session)
        }
    }

    /// Colours Rust paints are fixed values, not dynamic system colours, so
    /// Rust is told when the appearance changes and repaints them.
    override func traitCollectionDidChange(_ previous: UITraitCollection?) {
        super.traitCollectionDidChange(previous)
        if previous?.userInterfaceStyle != traitCollection.userInterfaceStyle, session != 0 {
            krabik_ios_set_color_scheme(session, traitCollection.userInterfaceStyle == .dark)
        }
        if previous?.preferredContentSizeCategory != traitCollection.preferredContentSizeCategory {
            applyTextScale()
        }
    }

    /// Rust sets fonts by point size, which do not follow the text size the
    /// user chose in Settings. Rust is told the factor and scales its texts.
    private func applyTextScale() {
        guard session != 0 else { return }
        let scale = UIFontMetrics.default.scaledValue(for: 100, compatibleWith: traitCollection) / 100
        guard scale != textScale else { return }
        textScale = scale
        krabik_ios_set_text_scale(session, Double(scale))
    }

    /// The factor Rust was told last.
    private var textScale: CGFloat = 1

    override func viewDidAppear(_ animated: Bool) {
        super.viewDidAppear(animated)
        // An appearance and a theme chosen before the view had a window.
        applyAppearance()
        applyTheme()
    }

    override func viewDidLoad() {
        super.viewDidLoad()

        mainHost = RustHostView(frame: view.bounds)
        session = krabik_ios_create(
            Unmanaged.passUnretained(mainHost).toOpaque(),
            Double(view.bounds.width),
            Double(view.bounds.height),
            traitCollection.userInterfaceStyle == .dark,
            Self.languageTag()
        )
        mainHost.bindMain(session: session)
        applyTextScale()
        mainHost.frame = view.bounds
        mainHost.autoresizingMask = [.flexibleWidth, .flexibleHeight]

        navigation = UINavigationController(rootViewController: hostController(mainHost))
        navigation.setNavigationBarHidden(true, animated: false)
        // The swipe-back gesture is the one place UIKit changes the stack
        // by itself. It is allowed only while Rust says back is available,
        // and Rust is told when the gesture completes; see
        // `navigationController(_:didShow:animated:)`.
        navigation.delegate = self
        navigation.interactivePopGestureRecognizer?.delegate = self

        addChild(navigation)
        navigation.view.frame = view.bounds
        navigation.view.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        view.addSubview(navigation.view)
        navigation.didMove(toParent: self)

        // The system tab bar spans the bottom edge, including the area under
        // the home indicator, and keeps its standard 49pt content height.
        tabBar.delegate = self
        tabBar.isHidden = true
        tabBar.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(tabBar)
        NSLayoutConstraint.activate([
            tabBar.leadingAnchor.constraint(equalTo: view.leadingAnchor),
            tabBar.trailingAnchor.constraint(equalTo: view.trailingAnchor),
            tabBar.bottomAnchor.constraint(equalTo: view.bottomAnchor),
            tabBar.topAnchor.constraint(
                equalTo: view.safeAreaLayoutGuide.bottomAnchor,
                constant: -Self.tabBarHeight
            ),
        ])

        installFloatingActionButton()
        installDrawer()

        krabik_ios_set_controller(session, Unmanaged.passUnretained(self).toOpaque())

        Self.current = self
        if let url = Self.pendingURL {
            Self.pendingURL = nil
            krabik_ios_open_url(session, url.absoluteString)
        }

        // Subscriptions such as timers only run while the app is in front.
        let center = NotificationCenter.default
        center.addObserver(
            self, selector: #selector(becameActive),
            name: UIApplication.willEnterForegroundNotification, object: nil
        )
        center.addObserver(
            self, selector: #selector(becameInactive),
            name: UIApplication.didEnterBackgroundNotification, object: nil
        )
        // An application that keeps its strings in Rust follows the language.
        center.addObserver(
            self, selector: #selector(localeChanged),
            name: NSLocale.currentLocaleDidChangeNotification, object: nil
        )
    }

    /// The user's first language, as a BCP 47 tag such as "pl-PL".
    private static func languageTag() -> String {
        Locale.preferredLanguages.first ?? Locale.current.identifier
    }

    @objc private func localeChanged() {
        if session != 0 { krabik_ios_set_locale(session, Self.languageTag()) }
    }

    @objc private func becameActive() {
        if session != 0 { krabik_ios_set_active(session, true) }
    }

    @objc private func becameInactive() {
        if session != 0 { krabik_ios_set_active(session, false) }
    }

    @objc func krabikPush(_ host: Int64, transition: Int) {
        let hostView = RustHostView(frame: .zero)
        hostView.bind(session: session, host: UInt64(host))
        let vc = hostController(hostView)
        var controllers = rustStack
        // Rust owns the stack, so the system back button asks Rust instead of
        // popping on its own. The first screen has none.
        expectedScreens += 1
        if controllers.count > 1 {
            vc.navigationItem.backAction = UIAction { [weak self] _ in self?.backTapped() }
        } else {
            vc.navigationItem.hidesBackButton = true
        }
        controllers.append(vc)
        setStack(controllers, transition: transition)
    }

    /// Pops `count` screens in one step, animated with the top screen's transition.
    @objc func krabikPop(_ count: Int, transition: Int) {
        let controllers = rustStack
        guard count > 0, controllers.count > 1 else { return }
        let kept = max(1, controllers.count - count)
        // Counted before the pop, so `didShow` can tell this pop from one
        // the user made.
        expectedScreens = max(0, expectedScreens - count)
        setStack(Array(controllers.prefix(kept)), transition: transition)
    }

    /// The screens as Rust last left them: the change waiting to be shown,
    /// or what is on screen.
    private var rustStack: [UIViewController] {
        pendingStack ?? navigation.viewControllers
    }

    /// Shows `controllers` once the current turn of the run loop is over.
    ///
    /// One render can pop a screen and push two others. UIKit drops a push
    /// or pop that arrives while another one animates, so every change of a
    /// turn is collected and shown as one `setViewControllers`, after any
    /// transition that is still running. The last change chooses the
    /// animation: a slide, a fade or none.
    private func setStack(_ controllers: [UIViewController], transition: Int) {
        pendingStack = controllers
        pendingTransition = transition
        guard !stackFlushScheduled else { return }
        stackFlushScheduled = true
        DispatchQueue.main.async { [weak self] in self?.flushStack() }
    }

    private func flushStack() {
        if let coordinator = navigation.transitionCoordinator {
            coordinator.animate(alongsideTransition: nil) { [weak self] _ in self?.flushStack() }
            return
        }
        stackFlushScheduled = false
        guard let controllers = pendingStack else { return }
        pendingStack = nil
        let animated = pendingTransition == 0
        if pendingTransition == 1 {
            addFadeTransition()
        }
        // The main host under the first screen has no bar.
        navigation.setNavigationBarHidden(controllers.count <= 1, animated: animated)
        navigation.setViewControllers(controllers, animated: animated)
    }

    @objc func krabikSetToolbar(
        _ title: String,
        subtitle: String,
        backTitle: String,
        hidden: Bool,
        actionLabels: [String],
        actionIcons: [String],
        menuMask: UInt64
    ) {
        guard let top = rustStack.last else { return }

        if subtitle.isEmpty {
            top.navigationItem.title = title
            top.navigationItem.titleView = nil
        } else {
            let titleLabel = UILabel()
            titleLabel.text = title
            titleLabel.font = .systemFont(ofSize: 17, weight: .semibold)
            titleLabel.textAlignment = .center
            let subtitleLabel = UILabel()
            subtitleLabel.text = subtitle
            subtitleLabel.font = .systemFont(ofSize: 12)
            subtitleLabel.textColor = .secondaryLabel
            subtitleLabel.textAlignment = .center
            let stack = UIStackView(arrangedSubviews: [titleLabel, subtitleLabel])
            stack.axis = .vertical
            stack.alignment = .center
            stack.spacing = 0
            stack.sizeToFit()
            top.navigationItem.titleView = stack
        }

        // The system back button takes its title from the screen below.
        let below = rustStack.dropLast().last
        below?.navigationItem.backButtonTitle = backTitle

        var items: [UIBarButtonItem] = []
        // The lines of the "more" menu; a pick is reported like a tap on
        // any other action, by its index.
        var menuLines: [UIAction] = []
        for index in actionLabels.indices {
            let label = actionLabels[index]
            if index < 64, menuMask & (UInt64(1) << UInt64(index)) != 0 {
                let session = self.session
                menuLines.append(UIAction(title: label) { _ in
                    krabik_ios_on_toolbar_action(session, UInt64(index))
                })
                continue
            }
            let iconName = actionIcons.indices.contains(index) ? actionIcons[index] : ""
            if iconName.isEmpty {
                let item = UIBarButtonItem(
                    title: label,
                    style: .plain,
                    target: self,
                    action: #selector(toolbarTapped(_:))
                )
                item.tag = index
                items.append(item)
            } else {
                let button = UIButton(type: .system)
                button.setTitle(label, for: .normal)
                if let image = toolbarImage(iconName) {
                    button.setImage(image, for: .normal)
                }
                button.sizeToFit()
                button.tag = index
                button.addTarget(self, action: #selector(toolbarTapped(_:)), for: .touchUpInside)
                items.append(UIBarButtonItem(customView: button))
            }
        }
        if !menuLines.isEmpty {
            let more = UIBarButtonItem(
                image: UIImage(systemName: "ellipsis.circle"),
                menu: UIMenu(children: menuLines)
            )
            more.accessibilityLabel = "More"
            // The first item is the one at the trailing edge.
            items.insert(more, at: 0)
        }
        top.navigationItem.rightBarButtonItems = items
        // An app without a navigation stack shows its bar on the root.
        navigation.setNavigationBarHidden(hidden, animated: false)
    }

    @objc private func toolbarTapped(_ sender: Any) {
        // Each item's tag is its index in the screen's toolbar actions.
        let index: Int
        if let item = sender as? UIBarButtonItem {
            index = item.tag
        } else if let button = sender as? UIButton {
            index = button.tag
        } else {
            return
        }
        krabik_ios_on_toolbar_action(session, UInt64(index))
    }

    private func toolbarImage(_ name: String) -> UIImage? {
        UIImage(systemName: name) ?? UIImage(named: name)
    }

    private func addFadeTransition() {
        let transition = CATransition()
        transition.duration = Self.transitionSeconds
        transition.type = .fade
        transition.timingFunction = CAMediaTimingFunction(name: .easeInEaseOut)
        navigation.view.layer.add(transition, forKey: kCATransition)
    }

    /// Switches between the main app root and the navigation screens.
    @objc func krabikSetRootVisible(_ visible: Bool) {
        mainHost.isHidden = !visible
        navigation.setNavigationBarHidden(visible, animated: true)
    }

    // MARK: - Bottom navigation

    /// Applies the top screen's tab bar; no items hides it.
    @objc func krabikSetBottomNavigation(_ labels: [String], icons: [String], selected: Int) {
        if labels != tabLabels || icons != tabIcons {
            tabLabels = labels
            tabIcons = icons
            tabBar.items = labels.indices.map { index in
                let name = icons.indices.contains(index) ? icons[index] : ""
                let image = name.isEmpty ? nil : toolbarImage(name)
                return UITabBarItem(title: labels[index], image: image, tag: index)
            }
        }
        if let items = tabBar.items, !items.isEmpty {
            tabBar.selectedItem = items[min(max(selected, 0), items.count - 1)]
        }
        tabBar.isHidden = labels.isEmpty
        // Keeps every screen's content above the bar.
        navigation.additionalSafeAreaInsets.bottom = labels.isEmpty ? 0 : Self.tabBarHeight
        placeFloatingActionButton()
    }

    // MARK: - Floating action button

    private func installFloatingActionButton() {
        fab.configuration?.cornerStyle = .capsule
        fab.configuration?.imagePadding = 8
        fab.configuration?.contentInsets = NSDirectionalEdgeInsets(
            top: 14, leading: 20, bottom: 14, trailing: 20
        )
        fab.layer.shadowColor = UIColor.black.cgColor
        fab.layer.shadowOpacity = 0.25
        fab.layer.shadowRadius = 6
        fab.layer.shadowOffset = CGSize(width: 0, height: 3)
        fab.isHidden = true
        fab.addTarget(self, action: #selector(fabTapped), for: .touchUpInside)
        fab.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(fab)
        fabAboveTabBar = fab.bottomAnchor.constraint(equalTo: tabBar.topAnchor, constant: -16)
        fabAboveSafeArea = fab.bottomAnchor.constraint(
            equalTo: view.safeAreaLayoutGuide.bottomAnchor, constant: -16
        )
        NSLayoutConstraint.activate([
            fab.trailingAnchor.constraint(
                equalTo: view.safeAreaLayoutGuide.trailingAnchor, constant: -16
            ),
            fabAboveSafeArea,
        ])
    }

    /// Keeps the button above the tab bar while one is showing.
    private func placeFloatingActionButton() {
        fabAboveSafeArea.isActive = tabBar.isHidden
        fabAboveTabBar.isActive = !tabBar.isHidden
    }

    /// Applies the top screen's floating action button; hidden when not `visible`.
    @objc func krabikSetFab(_ label: String, icon: String, visible: Bool) {
        fab.configuration?.title = label
        fab.configuration?.image = icon.isEmpty ? nil : toolbarImage(icon)
        fab.accessibilityLabel = label
        fab.isHidden = !visible
    }

    @objc private func fabTapped() {
        krabik_ios_on_chrome_event(session, Self.eventFab, 0)
    }

    // MARK: - Drawer

    private func installDrawer() {
        drawer.frame = view.bounds
        drawer.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        drawer.onSelect = { [weak self] index in
            guard let self else { return }
            // Rust decides what the choice does, including closing the drawer.
            krabik_ios_on_chrome_event(self.session, Self.eventDrawerSelected, Int64(index))
        }
        drawer.onClose = { [weak self] in
            guard let self else { return }
            krabik_ios_on_chrome_event(self.session, Self.eventDrawerClosed, 0)
        }
        view.addSubview(drawer)

        let edge = UIScreenEdgePanGestureRecognizer(target: self, action: #selector(edgePanned(_:)))
        edge.edges = .left
        view.addGestureRecognizer(edge)
    }

    /// Applies the top screen's drawer. Without one (`present` false) there
    /// is no menu button and the edge swipe does nothing. `selected` is the
    /// highlighted item, or -1 for none.
    @objc func krabikSetDrawer(
        _ labels: [String],
        icons: [String],
        selected: Int,
        present: Bool,
        open: Bool
    ) {
        drawerPresent = present
        drawer.configure(labels: labels, icons: icons, selected: selected)
        drawer.setOpen(present && open, animated: true)
        updateMenuButton()
    }

    /// The first screen has no back button; with a drawer it gets a menu
    /// button in that place.
    private func updateMenuButton() {
        let controllers = rustStack
        // The root screen is the main host when the app has no navigation
        // stack, and the first pushed screen when it has one.
        guard controllers.count <= 2, let root = controllers.last else { return }
        if drawerPresent {
            let menu = UIBarButtonItem(
                image: UIImage(systemName: "line.3.horizontal"),
                style: .plain,
                target: self,
                action: #selector(menuTapped)
            )
            menu.accessibilityLabel = "Menu"
            root.navigationItem.leftBarButtonItem = menu
        } else {
            root.navigationItem.leftBarButtonItem = nil
        }
    }

    @objc private func menuTapped() {
        openDrawerForUser()
    }

    @objc private func edgePanned(_ gesture: UIScreenEdgePanGestureRecognizer) {
        // On a pushed screen the leading edge belongs to "back".
        if gesture.state == .began, navigation.viewControllers.count <= 2 {
            openDrawerForUser()
        }
    }

    private func openDrawerForUser() {
        guard drawerPresent, !drawer.isOpen else { return }
        drawer.setOpen(true, animated: true)
        krabik_ios_on_chrome_event(session, Self.eventDrawerOpened, 0)
    }

    // MARK: - Snackbar

    /// Shows a snackbar above the floating action button or the tab bar. An
    /// empty `action` means no action button.
    @objc func krabikShowSnackbar(_ message: String, action: String) {
        krabikDismissSnackbar()
        let bar = KrabikSnackbarView(message: message, action: action)
        bar.onAction = { [weak self] in
            guard let self else { return }
            self.removeSnackbar(animated: true)
            krabik_ios_on_chrome_event(self.session, Self.eventSnackbarAction, 0)
        }
        let swipe = UISwipeGestureRecognizer(target: self, action: #selector(snackbarSwiped))
        swipe.direction = .down
        bar.addGestureRecognizer(swipe)

        bar.translatesAutoresizingMaskIntoConstraints = false
        view.insertSubview(bar, belowSubview: drawer)
        let above: NSLayoutYAxisAnchor
        if !fab.isHidden {
            above = fab.topAnchor
        } else if !tabBar.isHidden {
            above = tabBar.topAnchor
        } else {
            above = view.safeAreaLayoutGuide.bottomAnchor
        }
        NSLayoutConstraint.activate([
            bar.leadingAnchor.constraint(
                equalTo: view.safeAreaLayoutGuide.leadingAnchor, constant: 16
            ),
            bar.trailingAnchor.constraint(
                equalTo: view.safeAreaLayoutGuide.trailingAnchor, constant: -16
            ),
            bar.bottomAnchor.constraint(equalTo: above, constant: -12),
        ])
        bar.alpha = 0
        UIView.animate(withDuration: 0.2) { bar.alpha = 1 }
        snackbar = bar
        UIAccessibility.post(notification: .announcement, argument: message)

        // The same few seconds a Material snackbar stays up.
        snackbarTimer = Timer.scheduledTimer(withTimeInterval: 4, repeats: false) { [weak self] _ in
            self?.snackbarLeftByItself()
        }
    }

    /// Removes the snackbar, if any, without reporting it.
    @objc func krabikDismissSnackbar() {
        removeSnackbar(animated: false)
    }

    @objc private func snackbarSwiped() {
        snackbarLeftByItself()
    }

    private func snackbarLeftByItself() {
        guard snackbar != nil else { return }
        removeSnackbar(animated: true)
        krabik_ios_on_chrome_event(session, Self.eventSnackbarDismissed, 0)
    }

    private func removeSnackbar(animated: Bool) {
        snackbarTimer?.invalidate()
        snackbarTimer = nil
        guard let bar = snackbar else { return }
        snackbar = nil
        if animated {
            UIView.animate(
                withDuration: 0.2,
                animations: { bar.alpha = 0 },
                completion: { _ in bar.removeFromSuperview() }
            )
        } else {
            bar.removeFromSuperview()
        }
    }

    // What `krabik_ios_on_chrome_event` reports; Rust decodes the same
    // numbers in `ChromeEvent::from_code`.
    /// The length of a fade between screens; Android's `krabik_transition_ms`.
    private static let transitionSeconds: CFTimeInterval = 0.28

    // What `krabik_ios_on_chrome_event` reports. The numbers are defined by
    // `ChromeEvent` in Rust, and a Rust test compares these with them.
    private static let eventFab: Int64 = 0
    private static let eventDrawerSelected: Int64 = 1
    private static let eventDrawerOpened: Int64 = 2
    private static let eventDrawerClosed: Int64 = 3
    private static let eventSnackbarAction: Int64 = 4
    private static let eventSnackbarDismissed: Int64 = 5

    // MARK: - Dialog

    /// Shows the system alert. `roles` holds one code per button: 0 default,
    /// 1 cancel, 2 destructive. A pressed button reports its index.
    @objc func krabikShowDialog(
        _ title: String,
        message: String,
        labels: [String],
        roles: [NSNumber]
    ) {
        krabikDismissDialog()
        let alert = UIAlertController(
            title: title,
            message: message.isEmpty ? nil : message,
            preferredStyle: .alert
        )
        var hasCancel = false
        for index in labels.indices {
            let role = roles.indices.contains(index) ? roles[index].intValue : 0
            let style: UIAlertAction.Style
            switch role {
            // UIKit allows a single cancel action.
            case 1 where !hasCancel:
                hasCancel = true
                style = .cancel
            case 2:
                style = .destructive
            default:
                style = .default
            }
            alert.addAction(UIAlertAction(title: labels[index], style: style) { [weak self] _ in
                self?.dialogClosed(button: index)
            })
        }
        if labels.isEmpty {
            // An alert without buttons could never be closed.
            alert.addAction(UIAlertAction(title: "OK", style: .default) { [weak self] _ in
                self?.dialogClosed(button: -1)
            })
        }
        self.alert = alert
        topPresenter().present(alert, animated: true)
    }

    /// Closes the system alert without reporting anything back.
    @objc func krabikDismissDialog() {
        alert?.dismiss(animated: true)
        alert = nil
    }

    private func dialogClosed(button: Int) {
        alert = nil
        krabik_ios_on_dialog_action(session, Int64(button))
    }

    // MARK: - Sheet

    /// Presents the native sheet around a Rust host, sized to its content.
    ///
    /// Rust calls this while it holds the session lock, so the work is
    /// deferred one main-queue turn: the content is rendered first, and its
    /// height becomes the sheet's detent.
    @objc func krabikPresentSheet(_ host: Int64) {
        pendingSheet = host
        DispatchQueue.main.async { [weak self] in
            guard let self, self.pendingSheet == host else { return }
            self.pendingSheet = nil

            let hostView = RustHostView(frame: self.view.bounds)
            hostView.backgroundColor = .clear
            hostView.bindNow(session: self.session, host: UInt64(host))
            self.sheetContentHeight =
                CGFloat(krabik_ios_content_height(self.session, UInt64(host)))

            let controller = self.hostController(hostView)
            controller.modalPresentationStyle = .pageSheet
            if let presentation = controller.sheetPresentationController {
                presentation.detents = [
                    // Read each time the detent is resolved, so the sheet can
                    // follow its content; see `krabikSetSheetHeight`.
                    .custom { [weak self] context in
                        min(self?.sheetContentHeight ?? 0, context.maximumDetentValue)
                    },
                ]
                presentation.prefersGrabberVisible = true
            }
            controller.presentationController?.delegate = self
            self.sheet = controller
            self.topPresenter().present(controller, animated: true)
        }
    }

    /// The content of the sheet on screen changed height: resize the sheet
    /// to fit it.
    @objc func krabikSetSheetHeight(_ height: Double) {
        sheetContentHeight = CGFloat(height)
        guard let presentation = sheet?.sheetPresentationController else { return }
        presentation.animateChanges {
            presentation.invalidateDetents()
        }
    }

    /// Dismisses the sheet without reporting anything back.
    @objc func krabikDismissSheet() {
        pendingSheet = nil
        sheet?.dismiss(animated: true)
        sheet = nil
    }

    // MARK: - Helpers

    /// Wraps a Rust host in a controller that keeps it inside the safe area,
    /// so content never sits under the status bar, home indicator or tab bar.
    private func hostController(
        _ host: RustHostView,
        background: UIColor? = nil
    ) -> UIViewController {
        let controller = UIViewController()
        controller.view.backgroundColor =
            background ?? KrabikTheme.color(KrabikTheme.background) ?? .systemBackground
        // The controller's view paints the page, safe areas included, so it
        // can follow the theme; the host on it stays see-through.
        host.backgroundColor = .clear
        host.translatesAutoresizingMaskIntoConstraints = false
        controller.view.addSubview(host)
        let guide = controller.view.safeAreaLayoutGuide
        NSLayoutConstraint.activate([
            host.topAnchor.constraint(equalTo: guide.topAnchor),
            host.bottomAnchor.constraint(equalTo: guide.bottomAnchor),
            host.leadingAnchor.constraint(equalTo: guide.leadingAnchor),
            host.trailingAnchor.constraint(equalTo: guide.trailingAnchor),
        ])
        return controller
    }

    /// The controller that can present right now: the topmost presented one.
    private func topPresenter() -> UIViewController {
        var top: UIViewController = self
        while let next = top.presentedViewController, !next.isBeingDismissed {
            top = next
        }
        return top
    }

    private static let tabBarHeight: CGFloat = 49

    @objc private func backTapped() {
        _ = krabik_ios_on_back(session)
    }

    /// Makes the application light or dark whatever the device shows, or
    /// lets it follow the device again: 0 follows, 1 is light, 2 is dark.
    @objc func krabikSetAppearance(_ appearance: Int) {
        switch appearance {
        case 1: chosenAppearance = .light
        case 2: chosenAppearance = .dark
        default: chosenAppearance = .unspecified
        }
        // Rust calls this in the middle of a render. The override changes
        // the traits, which reports the new colour scheme back to Rust, so
        // it has to wait until the render is over.
        DispatchQueue.main.async { [weak self] in self?.applyAppearance() }
    }

    /// Colours the chrome with the application's theme: `count` ARGB values,
    /// a light and a dark one per role, in the order `KrabikTheme` lists.
    /// Everything already on screen is recoloured; what is created later
    /// reads `KrabikTheme`.
    @objc func krabikSetTheme(_ colors: UnsafePointer<Int32>, count: Int) {
        KrabikTheme.set(Array(UnsafeBufferPointer(start: colors, count: count)))
        applyTheme()
    }

    private func applyTheme() {
        guard let primary = KrabikTheme.color(KrabikTheme.primary),
              let surface = KrabikTheme.color(KrabikTheme.surface),
              let onSurface = KrabikTheme.color(KrabikTheme.onSurface),
              let background = KrabikTheme.color(KrabikTheme.background),
              let surfaceContainer = KrabikTheme.color(KrabikTheme.surfaceContainer),
              let primaryContainer = KrabikTheme.color(KrabikTheme.primaryContainer),
              let onPrimaryContainer = KrabikTheme.color(KrabikTheme.onPrimaryContainer)
        else { return }

        // The tint reaches bar buttons, the tab bar's selection and system
        // controls; the window carries it to alerts and sheets too.
        view.tintColor = primary
        view.window?.tintColor = primary

        let bar = UINavigationBarAppearance()
        bar.configureWithOpaqueBackground()
        bar.backgroundColor = surface
        bar.titleTextAttributes = [.foregroundColor: onSurface]
        bar.largeTitleTextAttributes = [.foregroundColor: onSurface]
        navigation.navigationBar.standardAppearance = bar
        navigation.navigationBar.scrollEdgeAppearance = bar
        navigation.navigationBar.compactAppearance = bar

        let tabs = UITabBarAppearance()
        tabs.configureWithOpaqueBackground()
        tabs.backgroundColor = surfaceContainer
        tabBar.standardAppearance = tabs
        tabBar.scrollEdgeAppearance = tabs

        fab.configuration?.baseBackgroundColor = primaryContainer
        fab.configuration?.baseForegroundColor = onPrimaryContainer

        for controller in rustStack {
            controller.view.backgroundColor = background
        }
        sheet?.view.backgroundColor = background

        // Switches Rust creates later take the accent through the proxy;
        // the ones on screen are recoloured here.
        UISwitch.appearance().onTintColor = primary
        recolorSwitches(in: view, with: primary)
    }

    private func recolorSwitches(in view: UIView, with color: UIColor) {
        if let control = view as? UISwitch {
            control.onTintColor = color
        }
        for child in view.subviews {
            recolorSwitches(in: child, with: color)
        }
    }

    /// The window carries the override, so alerts and sheets presented over
    /// this controller follow it as well.
    private func applyAppearance() {
        overrideUserInterfaceStyle = chosenAppearance
        view.window?.overrideUserInterfaceStyle = chosenAppearance
    }

    /// Whether Rust currently handles back. Arms the swipe-back gesture.
    @objc func krabikSetBackEnabled(_ enabled: Bool) {
        backEnabled = enabled
    }
}

extension KrabikHostController: UINavigationControllerDelegate, UIGestureRecognizerDelegate {
    /// The swipe-back gesture may start on a pushed screen while the
    /// application handles back. The first screen of the stack sits on the
    /// hidden main host and is never swiped away.
    func gestureRecognizerShouldBegin(_ gesture: UIGestureRecognizer) -> Bool {
        guard gesture === navigation.interactivePopGestureRecognizer else { return true }
        return backEnabled && navigation.viewControllers.count > 2
    }

    /// Fewer screens than Rust asked for means the user completed the
    /// swipe-back gesture. A cancelled gesture leaves the count alone.
    func navigationController(
        _ navigationController: UINavigationController,
        didShow viewController: UIViewController,
        animated: Bool
    ) {
        // While Rust's own changes wait to be shown, a shorter stack is not
        // the user's doing.
        guard pendingStack == nil else { return }
        let shown = navigation.viewControllers.count - 1
        guard shown < expectedScreens else { return }
        expectedScreens = shown
        // Never from inside a call Rust made into this controller.
        DispatchQueue.main.async { [weak self] in
            guard let self, self.session != 0 else { return }
            krabik_ios_on_native_pop(self.session)
        }
    }
}

extension KrabikHostController: UITabBarDelegate {
    func tabBar(_ tabBar: UITabBar, didSelect item: UITabBarItem) {
        krabik_ios_on_bottom_navigation_selected(session, UInt64(item.tag))
    }
}

extension KrabikHostController: UIAdaptivePresentationControllerDelegate {
    /// The user swiped the sheet away or tapped outside it.
    func presentationControllerDidDismiss(_ presentationController: UIPresentationController) {
        sheet = nil
        krabik_ios_on_modal_dismiss(session)
    }
}

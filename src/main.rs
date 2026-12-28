use objc2::{AnyThread, MainThreadMarker, define_class, msg_send, rc::Retained, sel};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSMenu, NSMenuItem, NSStatusBar,
    NSVariableStatusItemLength,
};
use objc2_foundation::{NSObject, NSObjectProtocol, NSString};

define_class!(
    #[unsafe(super(NSObject))]
    struct MenuHandler;

    impl MenuHandler {
        #[unsafe(method(Hello:))]
        fn say_hello(&self, _sender: &NSMenuItem) {
            println!("Hello, world!");
        }
    }

    unsafe impl NSObjectProtocol for MenuHandler {}
);

impl MenuHandler {
    fn new() -> Retained<Self> {
        let this = Self::alloc();
        unsafe { msg_send![this, init] }
    }
}

fn main() {
    let mtm = MainThreadMarker::new().unwrap();

    let handler = MenuHandler::new();

    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);

    let status_bar = NSStatusBar::systemStatusBar();
    let item = status_bar.statusItemWithLength(NSVariableStatusItemLength);

    let button = item.button(mtm).unwrap();
    button.setTitle(&NSString::from_str("💡"));

    let menu = NSMenu::new(mtm);

    let menu_item = unsafe {
        menu.addItemWithTitle_action_keyEquivalent(
            &NSString::from_str("Hello"),
            Some(sel!(Hello:)),
            &NSString::from_str(""),
        )
    };

    unsafe {
        menu_item.setTarget(Some(&*handler));
    }

    item.setMenu(Some(&menu));

    app.run();
}

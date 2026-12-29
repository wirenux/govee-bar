use std::cell::Cell;
use std::net::UdpSocket;

use objc2::{AnyThread, DefinedClass, MainThreadMarker, define_class, msg_send, rc::Retained, sel};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSMenu, NSMenuItem, NSStatusBar,
    NSVariableStatusItemLength,
};
use objc2_foundation::{NSObject, NSObjectProtocol, NSString};

struct BulbController {
    ip: String,
    socket: UdpSocket,
    is_on: Cell<bool>,
}

impl BulbController {
    fn new(ip: String) -> Self {
        let socket = UdpSocket::bind("0.0.0.0:0").expect("Could not bind UDP socket");
        Self {
            ip,
            socket,
            is_on: Cell::new(false),
        }
    }

    pub fn set_color(&self, r: u8, g: u8, b: u8) {
        println!("r: {r}, g: {g}, b:{b}");
    }
}

define_class!(
    #[unsafe(super(NSObject))]
    #[ivars = BulbController]
    struct MenuHandler;

    impl MenuHandler {
        #[unsafe(method(Hello:))]
        fn say_hello(&self, _sender: &NSMenuItem) {
            println!("Hello, world!");
        }

        #[unsafe(method(setColor:))]
        fn set_color(&self, sender: &NSMenuItem) {
            match sender.tag() {
                0 => self.ivars().set_color(255, 0, 0),
                1 => self.ivars().set_color(0, 255, 0),
                _ => println!("unknown color tag"),
            }
            println!("color tag: {}", sender.tag())
        }

        #[unsafe(method(setBrightness:))]
        fn set_brightness(&self, sender: &NSMenuItem) {
            println!("brightness tag: {}", sender.tag())
        }
    }

    unsafe impl NSObjectProtocol for MenuHandler {}
);

impl MenuHandler {
    fn new(bulb: BulbController) -> Retained<Self> {
        let this = Self::alloc().set_ivars(bulb);
        unsafe { msg_send![super(this), init] }
    }
}

fn main() {
    let mtm = MainThreadMarker::new().unwrap();

    let handler = MenuHandler::new(BulbController::new("0.0.0.0".into()));

    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);

    let status_bar = NSStatusBar::systemStatusBar();
    let item = status_bar.statusItemWithLength(NSVariableStatusItemLength);

    let button = item.button(mtm).unwrap();
    button.setTitle(&NSString::from_str("💡"));

    let menu = NSMenu::new(mtm);
    let color_sub_menu = NSMenu::new(mtm);
    let brightness_sub_menu = NSMenu::new(mtm);

    let items = [
        ("Toggle", Some(sel!(Hello:)), true),
        ("On", Some(sel!(Hello:)), true),
        ("Off", Some(sel!(Hello:)), true),
        ("Color", None, false),
        ("Brightness", None, false),
        ("Ambilight", Some(sel!(Hello:)), true),
        ("Quit", Some(sel!(terminate:)), false),
    ];

    let color = [
        ("Red", 0),
        ("Orange", 1),
        ("Yellow", 2),
        ("Green", 3),
        ("Cyan", 4),
        ("Blue", 5),
        ("Purple", 6),
        ("Pink", 7),
        ("White", 8),
        ("Warm 2700K", 9),
        ("Natural 4000K", 10),
        ("Cool 6500K", 11),
        ("Custom...", 12),
    ];

    let brightness = [("10%", 0), ("25%", 1), ("50%", 2), ("75%", 3), ("100%", 4)];

    for (title, action, use_handler) in items {
        let item = unsafe {
            menu.addItemWithTitle_action_keyEquivalent(
                &NSString::from_str(title),
                action,
                &NSString::from_str(""),
            )
        };

        if use_handler {
            unsafe { item.setTarget(Some(&*handler)) };
        }

        if matches!(title, "Off" | "Brightness") {
            menu.addItem(&NSMenuItem::separatorItem(mtm));
        }
    }

    // Color sub-menu fill
    for (name, tag) in color {
        let child = unsafe {
            color_sub_menu.addItemWithTitle_action_keyEquivalent(
                &NSString::from_str(name),
                Some(sel!(setColor:)),
                &NSString::from_str(""),
            )
        };

        unsafe {
            child.setTarget(Some(&*handler));
            child.setTag(tag);
        }

        if name == "White" {
            color_sub_menu.addItem(&NSMenuItem::separatorItem(mtm));
        }
    }

    // Brightness sub-menu fill
    for (name, tag) in brightness {
        let child = unsafe {
            brightness_sub_menu.addItemWithTitle_action_keyEquivalent(
                &NSString::from_str(name),
                Some(sel!(setBrightness:)),
                &NSString::from_str(""),
            )
        };

        unsafe {
            child.setTarget(Some(&*handler));
            child.setTag(tag);
        }
    }

    if let Some(color_item) = menu.itemWithTitle(&NSString::from_str("Color")) {
        color_item.setSubmenu(Some(&color_sub_menu));
    }

    if let Some(brightness_item) = menu.itemWithTitle(&NSString::from_str("Brightness")) {
        brightness_item.setSubmenu(Some(&brightness_sub_menu));
    }

    item.setMenu(Some(&menu));

    app.run();
}

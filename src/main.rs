use std::env;
use std::io::prelude::*;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::path::PathBuf;
use std::{cell::Cell, time::Duration};
use std::{fs, fs::File};

use socket2::{Domain, Protocol, SockAddr, Socket, Type};

use objc2::{AnyThread, DefinedClass, MainThreadMarker, define_class, msg_send, rc::Retained, sel};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSMenu, NSMenuItem, NSStatusBar,
    NSStatusBarButton, NSVariableStatusItemLength,
};
use objc2_foundation::{NSObject, NSObjectProtocol, NSString};

use inputbox::InputBox;

const COLORS: [(u8, u8, u8); 9] = [
    (255, 0, 0),     // 0 Red
    (255, 128, 0),   // 1 Orange
    (255, 255, 0),   // 2 Yellow
    (0, 255, 0),     // 3 Green
    (0, 255, 255),   // 4 Cyan
    (0, 0, 255),     // 5 Blue
    (128, 0, 255),   // 6 Purple
    (255, 0, 128),   // 7 Pink
    (255, 255, 255), // 8 White
];
const KELVINS: [u32; 3] = [2700, 4000, 6500]; // tags 9..=11
const BRIGHTNESS: [u8; 5] = [10, 25, 50, 75, 100]; // tags 0..=4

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

    fn discover() -> Option<String> {
        let receiver = UdpSocket::bind("0.0.0.0:4002").ok()?;
        receiver
            .set_read_timeout(Some(Duration::from_secs(3)))
            .ok()?;

        let wifi_ip: Ipv4Addr = if_addrs::get_if_addrs()
            .ok()?
            .into_iter()
            .find_map(|iface| match iface.ip() {
                IpAddr::V4(v4) if iface.name == "en0" => Some(v4),
                _ => None,
            })?;

        let sender = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP)).ok()?;
        sender.set_multicast_if_v4(&wifi_ip).ok()?;

        let dest: SockAddr = SocketAddr::from(([239, 255, 255, 250], 4001)).into();
        let scan = br#"{"msg":{"cmd":"scan","data":{"account_topic":"reserve"}}}"#;
        sender.send_to(scan, &dest).ok()?;

        let mut buf = [0u8; 4096];
        let (n, _) = receiver.recv_from(&mut buf).ok()?;

        let reply: serde_json::Value = serde_json::from_slice(&buf[..n]).ok()?;
        println!("{}", reply);
        reply["msg"]["data"]["ip"].as_str().map(String::from)
    }

    fn send(&self, cmd: &str, data: &str) {
        let msg = format!(r#"{{"msg":{{"cmd":"{cmd}","data":{data}}}}}"#);
        if let Err(e) = self
            .socket
            .send_to(msg.as_bytes(), (self.ip.as_str(), 4003))
        {
            eprintln!("error: {e}")
        }
    }

    fn turn(&self, on: bool) {
        self.is_on.set(on);
        self.send("turn", &format!(r#"{{"value":{}}}"#, on as u8));
    }

    fn set_brightness(&self, percent: u8) {
        self.send("brightness", &format!(r#"{{"value":{}}}"#, percent));
    }

    fn set_color(&self, r: u8, g: u8, b: u8) {
        self.send(
            "colorwc",
            &format!(r#"{{"color":{{"r":{r},"g":{g},"b":{b}}},"colorTemInKelvin":0}}"#),
        );
    }

    fn set_temp(&self, k: u32) {
        self.send(
            "colorwc",
            &format!(r#"{{"color":{{"r":255,"g":255,"b":255}},"colorTemInKelvin":{k}}}"#),
        );
    }
}

struct Ivars {
    bulb: BulbController,
    button: Retained<NSStatusBarButton>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[ivars = Ivars]
    struct MenuHandler;

    impl MenuHandler {
        #[unsafe(method(Hello:))]
        fn say_hello(&self, _sender: &NSMenuItem) {
            println!("Hello, world!");
        }

        #[unsafe(method(setColor:))]
        fn set_color(&self, sender: &NSMenuItem) {
            self.ensure_on();
            match sender.tag() {
                0..=8 => {
                    let (r, g, b) = COLORS[sender.tag() as usize];
                    self.ivars().bulb.set_color(r, g, b);
                }
                9..=11 => self
                    .ivars()
                    .bulb
                    .set_temp(KELVINS[(sender.tag() - 9) as usize]),
                _ => println!("custom color not implemented yet"),
            }
        }

        #[unsafe(method(setBrightness:))]
        fn set_brightness(&self, sender: &NSMenuItem) {
            self.ensure_on();
            self.ivars()
                .bulb
                .set_brightness(BRIGHTNESS[sender.tag() as usize]);
        }

        #[unsafe(method(turnOn:))]
        fn turn_on(&self, _sender: &NSMenuItem) {
            self.power(true);
        }

        #[unsafe(method(turnOff:))]
        fn turn_off(&self, _sender: &NSMenuItem) {
            self.power(false);
        }

        #[unsafe(method(toggle:))]
        fn toggle(&self, _sender: &NSMenuItem) {
            self.power(!self.ivars().bulb.is_on.get());
        }
    }

    unsafe impl NSObjectProtocol for MenuHandler {}
);

impl MenuHandler {
    fn new(bulb: BulbController, button: Retained<NSStatusBarButton>) -> Retained<Self> {
        let this = Self::alloc().set_ivars(Ivars { bulb, button });
        unsafe { msg_send![super(this), init] }
    }

    fn power(&self, on: bool) {
        self.ivars().bulb.turn(on);
        self.ivars()
            .button
            .setTitle(&NSString::from_str(if on { "💡" } else { "🌑" }));
    }

    fn ensure_on(&self) {
        if !self.ivars().bulb.is_on.get() {
            self.power(true);
        }
    }
}

fn ask_ip() -> Option<String> {
    let input = InputBox::new()
        .title("Please enter the Govee light's IP")
        .prompt("Example: 192.168.1.246");
    let text = input.show().ok()??;
    let text = text.trim();
    text.parse::<std::net::Ipv4Addr>().ok()?;
    Some(text.to_string())
}

fn main() {
    let mtm = MainThreadMarker::new().unwrap();

    let home = env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let config_path = home.join(".govee.conf");

    let cached_ip = fs::read_to_string(&config_path)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| s.parse::<Ipv4Addr>().is_ok());

    let (ip, from_cache) = match cached_ip {
        Some(ip) => (ip, true),
        None => {
            let ip: String = BulbController::discover()
                .or_else(ask_ip)
                .unwrap_or_else(|| "192.168.1.50".into());
            (ip, false)
        }
    };

    if !from_cache
        && let Err(e) = File::create(&config_path).and_then(|mut f| f.write_all(ip.as_bytes()))
    {
        eprintln!("warning: could not write {}: {e}", config_path.display());
    }

    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);

    let status_bar = NSStatusBar::systemStatusBar();
    let item = status_bar.statusItemWithLength(NSVariableStatusItemLength);

    let button = item.button(mtm).unwrap();
    button.setTitle(&NSString::from_str("🌑"));

    let handler = MenuHandler::new(BulbController::new(ip), button.clone());

    let menu = NSMenu::new(mtm);
    let color_sub_menu = NSMenu::new(mtm);
    let brightness_sub_menu = NSMenu::new(mtm);

    let items = [
        ("Toggle", Some(sel!(toggle:)), true),
        ("On", Some(sel!(turnOn:)), true),
        ("Off", Some(sel!(turnOff:)), true),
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

        if matches!(name, "White" | "Cool 6500K") {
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

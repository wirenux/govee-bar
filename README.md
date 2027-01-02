<p align="center">
    <img src="assets/1024px.png" height="256px" />
    <h1 align="center">Govee-bar</h1>
</p>

<p align="center">
    <img src="https://img.shields.io/badge/Rust-F54A2A.svg?e&logo=rust&logoColor=white" />
    <img src="https://img.shields.io/badge/macOS-000000?logo=apple&logoColor=F0F0F0" />
    <img src="https://img.shields.io/badge/License-MIT-green.svg?style=flat" />
    <img src="https://hackatime-badge.hackclub.com/U0B8A3MPYKH/govee-bar" />
    <br />
    A macOS menu bar app to control your Govee light, built in Rust, that uses less than 50MB of RAM
</p>

## Why does Govee-bar even exist ( °ヮ° ) ?

I just needed to control my light easily from my Mac without some shady app

## Images

| ![Color Menu](assets/menu-color.png)<br>**Color Menu** | ![Brightness Menu](assets/menu-brightness.png)<br>**Brightness Menu** |
| :---: | :---: |
| ![On](assets/on.png)<br>**On** | ![Off](assets/off.png)<br>**Off** |

## Features

- **Power control**: Toggle, On and Off from the menu bar. The icon shows the current state (💡 on / 🌑 off) and is synced with the light when the app starts
- **Colors**: 9 presets (Red, Orange, Yellow, Green, Cyan, Blue, Purple, Pink, White) and a **Custom...** option where you type any `R,G,B` value
- **White temperatures**: Warm `2700K`, Natural `4000K` and Cool `6500K`
- **Brightness**: 10%, 25%, 50%, 75% and 100%
- **[Ambilight](#ambilight)**
- **Automatic discovery**: finds your light on the local network, or you can enter its IP manually
- **Config file**: the light's IP is saved in `~/.govee.conf`

## Compatibility

- **OS**: macOS 12.3 or later
- **Light**: any Govee device that support the **LAN Control** API. (I tested it with a Govee H6008 bulb)

> [!IMPORTANT]
> LAN Control and WiFi must be enabled for your light in the **Govee Home** app (Device settings > LAN Control). Your Mac and your light must be on the same network

## Installation & Quick Start

The easiest way to get **Govee-bar** is to go to the [Github Release](https://github.com/wirenux/govee-bar/releases) and get the latest version `( ദ്ദി ˙ᗜ˙ )`. (Otherwise you can build the project from source on your own here: [Development](#development))

1. Launch **Govee-bar**, accept the WiFi scan (or enter the light's IP address if the scan doesn't find it)
2. Click the `💡` / `🌑` icon in your menu bar and pick what you want
3. Enjoy ! `ദ്ദി(˵ •̀ ᴗ - ˵ ) ✧`

### Ambilight

1. Click **Ambilight** in the menu
2. The first time, macOS will ask for **`Screen Recording`** permission. Allow it in *`System Settings > Privacy & Security > Screen Recording`*, then click **`Ambilight`** again
3. A checkmark shows that it is running. Click it again to stop it. Picking a color, a temperature or turning the light off also stops Ambilight

> [!NOTE]
> Ambilight only use the average color of your main display. Nothing is recorded or stored, and frames are reduced to a 16px-wide image before being processed.

## How it works

**Govee-bar** use the [Govee LAN API](https://app-h5.govee.com/user-manual/wlan-guide):

| Step | Address | Purpose |
| :--- | :--- | :--- |
| Discovery (scan) | `239.255.255.250:4001` (multicast) | Ask lights on the network to announce themselves |
| Discovery (reply) | `0.0.0.0:4002` (listening) | Receive the light's answer and its IP |
| Commands | `<light ip>:4003` | On/off, color, temperature, brightness, status |

The light's IP is cached in `~/.govee.conf`.

## Development

> [!IMPORTANT]
> You must have [Rust](https://rust-lang.org/) and [Cargo](https://doc.rust-lang.org/cargo/) installed on your computer

### Building Govee-bar from source

* Clone the repository with

```bash
git clone https://github.com/wirenux/govee-bar.git
cd govee-bar
```

* Then install the dependencies and run the program with:

```bash
cargo run --release
```

## Boring Stuff (¬⤙¬ )

### Use of AI

- Understanding how ambilight work

### Credits ₍^. .^₎⟆

This project is created by [@wirenux](https://github.com/wirenux) in [Rust](https://rust-lang.org/), using [objc2](https://docs.rs/objc2/), [block2](https://docs.rs/block2), [dispatch2](https://docs.rs/dispatch2), [inputbox](https://docs.rs/inputbox), [rfd](https://docs.rs/rfd/latest/rfd/), [socket2](https://docs.rs/socket2), [if-addrs](https://docs.rs/if-addrs) and [serde_json](https://docs.rs/serde_json).

Logo created by [@wirenux](https://github.com/wirenux) (using [Icon Composer](https://developer.apple.com/icon-composer/) and [Font Awesome](https://fontawesome.com/icons/classic/solid/lightbulb))

### Resources

- [Govee LAN API Documentation](https://app-h5.govee.com/user-manual/wlan-guide)

### License

This project is released under the [MIT License](./LICENSE)
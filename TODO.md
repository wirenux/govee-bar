- [x] Add every item in the list (don't need a real func behind it)
    - [x] Toggle
    - [x] On
    - [x] Off
    - [x] -- Separator --
    - [x] Color >
        - [x] Red
        - [x] Orange
        - [x] Yellow
        - [x] Green
        - [x] Cyan
        - [x] Blue
        - [x] Purple
        - [x] Pink
        - [x] White
        - [x] -- Separator --
        - [x] Warm 2700K
        - [x] Natural 4000K
        - [x] Cool 6500K
        - [x] Custom...
    - [x] Brightness >
        - [x] 10 %
        - [x] 25 %
        - [x] 50 %
        - [x] 75 %
        - [x] 100 %
    - [x] Ambilight
    - [x] Quit

- [x] Write all network func
    - [x] send
    - [x] on
    - [x] off
    - [x] toggle
    - [x] send rgb
    - [x] set brightness

- [x] Setup a discover func
    - [x] ask the user before to do a wifi scan (with rfd (Yes, No)). If no (or fail) ask for ip

- [x] Ask the user the bulb Ip
    - [x] Set up a input

- [x] Put ip in a config file

- [x] Title update based on the lamp state

- [x] Custom color input

- [x] For every error / warning put a rfd dialog

- [x] Ambilight

- [x] Get current state of lamp when starting the app

---

## Readme

you need to enable wifi for the light in the govee app + computer need to be on same wifi as the light

buble listen on port `4003`

whole app is 2MB and use ~50MB of ram

Sources: 

- https://www.peterarsenault.industries/posts/macos-status-bar-apps/part01/
- https://oneuptime.com/blog/post/2026-03-20-udp-broadcast-rust-ipv4/view

Use of AI:

- understanding how ambilight work

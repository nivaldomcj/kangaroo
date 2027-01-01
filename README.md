<div align="center">

# Kangaroo

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/readme/icon-dark.png">
  <img src="assets/readme/icon-light.png" alt="A kangaroo in mid-jump" width="128">
</picture>

One monitor, two computers, and no reaching for the button under the screen. Kangaroo is a small tray program that makes an LG monitor jump between a MacBook and a Windows laptop. It runs on both of them, and switches the picture only, not the keyboard or the mouse.

| macOS | Windows |
| --- | --- |
| <picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/menu-macos-dark.png"><img src="assets/readme/menu-macos-light.png" alt="The menu on macOS" width="257"></picture> | <picture><source media="(prefers-color-scheme: dark)" srcset="assets/readme/menu-windows-dark.png"><img src="assets/readme/menu-windows-light.png" alt="The menu on Windows" width="320"></picture> |

</div>

## What it does

- Switches the monitor from the tray menu, or with a shortcut that works in every program. Each input has its own.
- Starts at login, if you tick the box in the installed program.
- Keeps a small log, which says why if something couldn't be sent: in `~/Library/Logs/Kangaroo` on macOS, and in `%LOCALAPPDATA%\Kangaroo\logs` on Windows. Whether the monitor then obeyed is something only you can see.
- Suits light and dark mode, on both systems.

<div align="center">

| | macOS | Windows |
| --- | --- | --- |
| Switch to HDMI 1 | `⌃⌘1` | `Ctrl+Alt+1` |
| Switch to HDMI 2 | `⌃⌘2` | `Ctrl+Alt+2` |

</div>

## Will it work for you?

Probably not as it is, and that is on purpose. Kangaroo was made for one desk, and it is public to show how it works, not to support every monitor. It expects:

- an **LG 29WK500-P** with the computers on HDMI 1 and HDMI 2,
- a Mac with Apple silicon and macOS 13 or later,
- a 64-bit Windows 11 computer with an NVIDIA chip, and the LG as the only screen on that chip.

Please don't try it with another monitor. On Windows, Kangaroo can't tell which one it is: it assumes that the only screen on the NVIDIA chip is the LG, and writes to it.

## How it works

Most monitors can be controlled over the video cable, with a protocol called DDC/CI. The standard has a code for choosing the input, `0x60`, and this LG ignores it. It listens to a code of LG's own instead, `0xF4`.

Getting the bytes there is different on each system:

- **macOS** has no public way to do it on Apple silicon, so Kangaroo uses Apple's private `IOAVService`, as [m1ddc](https://github.com/waydabber/m1ddc) does.
- **Windows** has a public way, but the LG ignores what comes through it. So Kangaroo sends the bytes through NVIDIA's driver, with [NVAPI](https://github.com/NVIDIA/nvapi).

Writing to a monitor's own chip deserves some care. Only two packets can ever be sent, one for each input. They are written out in [the code](src/monitor.rs) instead of being calculated, so that no mistake can make a third one. Each request is sent exactly once.

## Build it

It is all Rust, without a web view: the program is about 1 MB. With [rustup](https://rustup.rs) installed:

```bash
cargo run --release  # Try it.
scripts/setup.sh     # Make the setup in target/setup: a .dmg or a setup.exe.
scripts/check.sh     # Run every check, as GitHub does for each push.
```

The scripts need Bash, which on Windows comes with Git. The `.dmg` also needs Xcode, for the icon, and the checks of the documents and scripts need [uv](https://docs.astral.sh/uv/).

## How it was made

Kangaroo was written together with AI agents, in small steps. Everything that reaches the monitor was tried on the real one. The rules they follow are in [AGENTS.md](AGENTS.md). Before a step is committed, several other agents review it, and every finding is checked against the code.

## Thanks

- [m1ddc](https://github.com/waydabber/m1ddc) by waydabber, for the way to the monitor on Apple silicon.
- [NVAPI](https://github.com/NVIDIA/nvapi) by NVIDIA.
- [Fluent Emoji](https://github.com/microsoft/fluentui-emoji) by Microsoft, for the kangaroo.

Kangaroo is under the [MIT licence](LICENSE). Code and pictures from others keep their own licences, which are in the files or next to them.

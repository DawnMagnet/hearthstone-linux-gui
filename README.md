# Hearthstone Linux Launcher

<p align="center">
  <img src="docs/images/logo-animation.webp" alt="Tux playing cards at the tavern counter: the animated launcher logo" width="240">
</p>

<p align="center">
  <img src="docs/images/readme-hero.svg" alt="hearthstone-linux-gui desktop launcher preview" width="920">
</p>

<p align="center">
  <a href="README.cn.md">中文说明</a>
  ·
  <a href="README.de.md">Deutsch</a>
  ·
  <a href="https://github.com/DawnMagnet/hearthstone-linux-gui/releases/latest">Latest release</a>
</p>

<p align="center">
  <img alt="Linux x86_64" src="https://img.shields.io/badge/Linux-x86__64-2f6f73?style=flat-square">
  <img alt="GTK4" src="https://img.shields.io/badge/GTK-4-4a86cf?style=flat-square">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-native-b94700?style=flat-square">
  <img alt="Packages" src="https://img.shields.io/badge/AppImage%20%7C%20DEB%20%7C%20RPM%20%7C%20Flatpak%20%7C%20Nix-ready-6750a4?style=flat-square">
</p>

**Hearthstone Linux Launcher** (`hearthstone-linux-gui`) is an unofficial,
community-made native GTK4 desktop manager for installing,
updating, logging into, and launching Hearthstone on Linux. It is migrated from
the original [`hearthstone-linux`](https://github.com/0xf4b1/hearthstone-linux)
project, but the old script-driven workflow has been replaced by a packaged
Rust application with a graphical interface.

No terminal workflow is required for normal users. Download a release, install
or open it with your desktop environment, click **Install / Update**, click
**Login**, then click **Play**.

## What Changed From The Original Project

The original `hearthstone-linux` proved that Hearthstone can run on Linux by
combining Blizzard's official game files with Unity's Linux runtime. This
project keeps that idea, but turns it into a desktop application that is easier
to distribute and maintain.

<p align="center">
  <img src="docs/images/readme-flow.svg" alt="Old script workflow replaced by a GTK4 desktop workflow" width="860">
</p>

| Original `hearthstone-linux` | This project |
| --- | --- |
| Script-oriented setup | GTK4/libadwaita desktop application |
| Manual command-line flow | Button-driven install, login, update, and launch |
| Python/Bash toolchain expected by users | Packaged runtime; no Python or Bash environment needed for normal use |
| External `keg` downloader workflow | Native Rust NGDP downloader with cache and verification |
| Distro-specific setup pain | AppImage, DEB, RPM, Flatpak, and native Nix package outputs |

## Highlights

- **One-click desktop experience**: install, update, login, and launch from a
  GTK4 window.
- **Translated interface**: English, German, French and Simplified Chinese; the
  launcher follows your system language and can be switched in the gear menu
  at the top right. The window stays open: labels, menus and status text
  update in place.
- **GameMode and MangoHud**: optional switches start the game through
  `gamemoderun` and with the MangoHud overlay when they are installed.
- **Game settings editor**: change the frame-rate limit, VSync and graphics
  quality, or edit `options.txt` and extra `client.config` entries, from the
  gear menu.
- **No command-line requirement**: release builds are meant for graphical
  installation and daily use.
- **No Python/Bash runtime requirement**: the launcher is a native Rust binary
  packaged with the libraries it needs.
- **Cross-distribution Linux packaging**: use the same project on NixOS,
  Debian, Ubuntu, Fedora, and other x86_64 Linux distributions.
- **Portable AppImage**: GTK/runtime layer bundled; glibc and drivers come from the host (glibc ≥ 2.34).
- **Native Nix package**: Nix users can consume a standard package output with
  desktop integration.
- **DEB/RPM installers**: package-manager friendly builds for common desktop
  distributions.
- **Resumable downloads**: Unity runtime downloads can continue from a partial
  file after interruption.
- **Cached game data**: downloaded NGDP content is cached and verified to avoid
  unnecessary network work.
- **No Steam dependency**: the AppImage carries a portable GTK layer (not
  glibc); the game itself is launched with the project's own runtime handling,
  not `steam-run`.

## Packages

<p align="center">
  <img src="docs/images/readme-packages.svg" alt="Release package formats: AppImage, DEB, RPM, and Nix" width="860">
</p>

| Package | Best for | User experience |
| --- | --- | --- |
| **AppImage** | Any x86_64 Linux desktop with glibc 2.34 or newer | Download and open the application directly |
| **DEB** | Debian, Ubuntu, Linux Mint, Pop!_OS, and related systems | Open with the graphical software installer |
| **RPM** | Fedora, RHEL-compatible, openSUSE-style workflows | Open with the graphical software installer |
| **Flatpak** | Any distribution with Flatpak, including immutable ones (Bazzite, Silverblue, SteamOS) and systems older than glibc 2.34 | `flatpak install --user ./hearthstone-linux-gui-*-x86_64.flatpak` |
| **Nix** | NixOS and Nix package users | Native package output with desktop file and launcher |

### System requirements

The AppImage and the native packages are built on the oldest still-supported
distribution that ships GTK 4 and libadwaita, Enterprise Linux 9 (glibc
2.34). Flatpak is built on the GNOME 51 SDK, and the Nix package is built by
the flake.

| | Minimum |
| --- | --- |
| CPU | x86_64 |
| glibc | **2.34** (RHEL/AlmaLinux/Rocky 9, Ubuntu 22.04, Debian 12, Fedora 35, openSUSE Leap 15.6/16 and newer) |
| GTK / libadwaita (DEB/RPM/Pacman) | GTK 4.0, libadwaita 1.0, GLib 2.66 from your distribution |
| GTK / libadwaita (AppImage) | Bundled (GTK 4.12, libadwaita 1.4); glibc, graphics drivers, fonts and X11/Wayland come from your system |
| Flatpak | Only Flatpak itself; the GNOME 51 runtime (with its own glibc and GTK) is installed from Flathub |

On NixOS, use the Nix package below; the AppImage needs `programs.nix-ld`
or `appimage-run`. Ubuntu 20.04, Debian 11 and RHEL 8 do not ship GTK 4, so
the AppImage and the native packages do not run there. The Flatpak does: it
brings the GNOME 51 runtime.

The AppImage and the DEB/RPM/Pacman packages come from one container build
(`packaging/linux/Dockerfile`); the Nix package is built by the flake. See
[`docs/design/packaging-pipeline.md`](docs/design/packaging-pipeline.md)
and [`packaging/README.md`](packaging/README.md).

### Building packages

The AppImage and the native packages are built on **AlmaLinux 9** (glibc
**2.34**), the oldest still-supported distribution that ships GTK 4 and
libadwaita. Newer hosts run these binaries without change. Flatpak is a
separate build; see [`packaging/README.md`](packaging/README.md).

```sh
# deb + rpm + pacman + AppImage → dist/
packaging/appimage/build.sh

# AppImage only
TARGET=appimage-out packaging/appimage/build.sh
```

The AppImage is assembled with pinned **linuxdeploy** /
**appimagetool** / **type2-runtime**. It bundles GTK/libadwaita/GLib from
EL9, but **never** bundles glibc or exports `LD_LIBRARY_PATH` (libraries are
found via `RUNPATH`). Native deb/rpm/pacman packages link against the host
GTK stack. CI (`.github/workflows/packaging.yml`) smoke-tests every artifact
on AlmaLinux 9, Ubuntu 22.04/24.04, Debian 12/13, Fedora, Arch, and openSUSE
Tumbleweed, including the hidden `--print-child-env` probe that catches
environment leaks into child processes.

## Installation For Users

1. Open the
   [latest release page](https://github.com/DawnMagnet/hearthstone-linux-gui/releases/latest).
2. Download the package that matches your system.
3. Open it with your desktop environment:
   - AppImage: open the downloaded AppImage. If your file manager asks for it,
     enable "Allow executing file as program" in file properties.
   - DEB/RPM: double-click the package and install it with your graphical
     software center.
   - Flatpak: `flatpak install --user ./hearthstone-linux-gui-*-x86_64.flatpak`
     (Flathub is added automatically for the GNOME runtime), then
     `flatpak run io.github.hearthstone_linux_gui`. Game files and settings
     live in `~/.var/app/io.github.hearthstone_linux_gui/`.
   - Nix/NixOS: install the native Nix package through your normal Nix workflow.
4. Launch **Hearthstone Linux Launcher** from the application menu.

After the app opens, the normal flow is:

1. Choose your **Region** and **Game language**. On first start both are
   preselected from your system language.
2. Click **Install / Update**.
3. Click **Login** and complete Battle.net login in your browser.
4. Return to the app and click **Play**.

The app stores user data under standard XDG locations in your home directory.
Interrupted Unity downloads are resumed automatically, and already downloaded
game data is reused when possible.

## Nix, NixOS, And Home Manager

This repository is a flake for `x86_64-linux`. It currently exposes package,
app, and development shell outputs; it does not expose dedicated NixOS or Home
Manager modules. Use the package output in your system or home package list.

Run the application directly from GitHub:

```sh
nix run github:DawnMagnet/hearthstone-linux-gui
```

Build outputs from a local checkout:

```sh
nix build .#default
nix build .#runtime
```

The available flake outputs are:

| Output | Purpose |
| --- | --- |
| `packages.x86_64-linux.default` | Native Nix package for the GTK launcher |
| `packages.x86_64-linux.runtime` | FHS runtime wrapper used to launch the downloaded Unity player |
| `apps.x86_64-linux.default` | `nix run` entrypoint |
| `devShells.x86_64-linux.default` | Rust/GTK development shell |

For NixOS flakes, add the repository as an input and install the package with
`environment.systemPackages`:

```nix
{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    hearthstone-linux-gui.url = "github:DawnMagnet/hearthstone-linux-gui";
  };

  outputs = { nixpkgs, hearthstone-linux-gui, ... }: {
    nixosConfigurations.my-host = nixpkgs.lib.nixosSystem {
      system = "x86_64-linux";
      modules = [
        ({ pkgs, ... }: {
          environment.systemPackages = [
            hearthstone-linux-gui.packages.${pkgs.stdenv.hostPlatform.system}.default
          ];
        })
      ];
    };
  };
}
```

For standalone Home Manager flakes, add it to `home.packages`:

```nix
{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    home-manager.url = "github:nix-community/home-manager";
    hearthstone-linux-gui.url = "github:DawnMagnet/hearthstone-linux-gui";
  };

  outputs = { nixpkgs, home-manager, hearthstone-linux-gui, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
    in
    {
      homeConfigurations.my-user = home-manager.lib.homeManagerConfiguration {
        inherit pkgs;
        modules = [
          {
            home.username = "my-user";
            home.homeDirectory = "/home/my-user";
            home.stateVersion = "25.05";
            home.packages = [
              hearthstone-linux-gui.packages.${system}.default
            ];
          }
        ];
      };
    };
}
```

If you use Home Manager as a NixOS module, put the same package expression in
`home-manager.users.<name>.home.packages`.

## How It Works

Hearthstone ships official data through Blizzard's NGDP distribution system.
The game is built with Unity, and the Linux Unity player can run the game data
after the platform layout is adapted.

This launcher automates that process:

1. Downloads the official Hearthstone game data for the selected region and
   locale.
2. Verifies and caches downloaded content.
3. Transforms the macOS-style payload into a Linux-ready layout.
4. Detects the required Unity version and installs the matching Linux Unity
   player.
5. Installs compatibility files and configuration needed by the game.
6. Registers the login callback handler and stores the encrypted token locally.
7. Launches the game through a controlled Linux runtime environment.

No proprietary Hearthstone files are stored in this repository or shipped in
the launcher packages. The application retrieves official files from their
upstream distribution endpoints during installation.

## HSReplay Collection Upload (Optional)

Off by default. When **Upload my collection after launch** is enabled in the
settings (or `hsreplay_sync = true` in the config file), the launcher reads
the card collection from the running game and uploads it to
[HSReplay.net](https://hsreplay.net), as Hearthstone Deck Tracker does on
Windows.

- **What is sent** to HSReplay.net: your Blizzard account id (hi/lo) and
  BattleTag (to link the account), your card collection, and your arcane dust
  balance when it could be read unambiguously. Nothing else is read or sent.
- **Login**: the first time, a browser opens for HSReplay's OAuth login. The
  token is stored in the launcher's config directory (`hsreplay-token.json`,
  mode 0600). Delete that file to log out.
- **How it reads the game**: through `/proc/<pid>/mem`, without writing to or
  injecting into the game. That needs ptrace access, which is only available
  with `kernel.yama.ptrace_scope` set to `0` or `1`, and only for a game
  started by this launcher (directly or through wrappers such as
  `gamemoderun`). With `2` or `3` the upload fails with a permission error.
- **Best effort**: the memory layout is fixed in the code (Unity 6000.3 on
  x86_64 Linux) and is not discovered at run time. After a game update that
  changes it, the upload may fail until the launcher is updated.
- **Terms of service**: reading another program's memory is a grey area under
  Blizzard's terms. The project is unofficial and the upload is opt-in; decide
  for yourself whether to use it, at your own risk.

## Status And Limitations

- Target architecture: **x86_64 Linux**.
- The game client runs, but this project is unofficial.
- The in-game shop may remain unavailable depending on upstream behavior.
- Use at your own risk. This project is not affiliated with Blizzard
  Entertainment.

## Troubleshooting

| Symptom | What to try |
| --- | --- |
| The app says **Login Required** | Click **Login** again and finish the browser flow (see [Browser login](#browser-login)). |
| `--write-token` says the token format is invalid | Keep the region prefix and both dashes (`XX-<32 characters>-<account id>`); the account id length varies between accounts. |
| The game closes the Battle.net connection with TLS errors | See [Certificate failures on rolling distros](#certificate-failures-on-rolling-distros). |
| The game window is solid white / flickers at launch | See [White or flickering window at launch](#white-or-flickering-window-at-launch). |
| Boards or hero skins freeze the display or glitch above Low graphics | While the game is running, press **ESC** → **Settings** → **Graphics Quality** → **Low**; the picture recovers immediately. The launcher's Game settings write `options.txt` for the next launch. See [Graphics freeze or glitches above Low](#graphics-freeze-or-glitches-above-low). |
| Play shows a black screen, or Install / Update reports missing stub libraries | Upgrade to the latest release and install the full package. See [Black screen or missing stub libraries](#black-screen-or-missing-stub-libraries). |
| Install was interrupted | Click **Install / Update** again; resumable and cached downloads will be reused. |
| The game does not launch after an update | Click **Install / Update** once to repair Unity/runtime files. |
| The game exits immediately with `Unable to load mono library` (NixOS flake) | Update the flake; the FHS environment now ships `zlib`, which the bundled Mono runtime requires. |
| A package opens but does not start on an unusual distro | Try the AppImage release (bundles GTK; uses your system glibc). |

### Browser login

Clicking **Login** registers the launcher as the system handler for the
`blizzard-hearthstone://` URL scheme and opens the Battle.net sign-in page.
After you sign in, the browser redirects to that scheme and the launcher
writes the login token automatically — no copy-paste needed. The token is
stored encrypted at `<game dir>/token`.

If the browser instead shows `http://localhost:0/...` failing with
`ERR_UNSAFE_PORT` (Chrome) or `NS_ERROR_PORT_ACCESS_NOT_ALLOWED`
(Firefox), the handler was not registered or your release predates the
callback fix. You can finish the login manually:

1. Copy the value of the `ST=` parameter from the blocked URL (everything
   after `ST=` up to the next `&`).
2. Run:
   ```sh
   hearthstone-linux-gui --write-token 'US-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx-1234567'
   ```
   With the AppImage: `./hearthstone-linux-gui_*.AppImage --write-token '...'`.
   Passing the whole failed URL to `--auth-callback` also works.

A valid token is a two-character region prefix, a dash, 32 alphanumeric
characters, a dash, and your numeric account id. If the command still rejects
the value, check that the region prefix was not stripped while copying.


#### Optional login window

Blizzard serves the Hearthstone login page for the game's built-in browser, so
in a regular browser its text is hard to read. If the separate program
`hearthstone-linux-gui-login` is installed, **Login** shows the page in its own
dark window instead and hands the token back directly. The window always has an
**Open in browser** button, for Google or Apple sign-in, password managers and
security keys; if the program is missing or fails, the browser is used as
before.

It lives in `login-helper/`, has its own lock file and needs WebKitGTK 6, so the
launcher and its packages never depend on it. The release packages (AppImage,
`.deb`, `.rpm`) and the Flatpak do **not** include the login window; it is
built and installed separately, and without it **Login** simply uses your
browser. The launcher looks for it next to its own executable and then on
`PATH`; development builds can set `HEARTHSTONE_LINUX_LOGIN_WINDOW` to another
path.

```sh
cargo build --release --locked --manifest-path login-helper/Cargo.toml
install -Dm755 login-helper/target/release/hearthstone-linux-gui-login ~/.local/bin/
```

### Certificate failures on rolling distros

If the game starts but cannot sign in to Battle.net, and
`~/.config/unity3d/Blizzard Entertainment/Hearthstone/Player.log` or
`<game dir>/Logs/**/BattleNet.log` contains
`Curl error 35 ... UnityTls error code: 7` or
`Ssl error ... CERTIFICATE_VERIFY_FAILED` / `ERROR_SDK_SOCKET_CLOSED (1901)`,
the game cannot find the system certificate store. The Unity player hard-codes
Debian/RHEL CA bundle paths that do not exist on openSUSE and some other
rolling distros. Related upstream discussion:
[0xf4b1/hearthstone-linux#108](https://github.com/0xf4b1/hearthstone-linux/issues/108).

On openSUSE Tumbleweed:

```sh
# 1) Provide the CA bundle paths the Unity player expects (once, needs root)
sudo ln -sf /var/lib/ca-certificates/ca-bundle.pem /etc/ssl/certs/ca-bundle.crt
sudo ln -sf /var/lib/ca-certificates/ca-bundle.pem /etc/ssl/certs/ca-certificates.crt

# 2) Import the system roots into Mono's user trust store
#    (cert-sync comes with the distro mono-core package)
cert-sync --user /etc/ssl/certs/ca-bundle.crt
```

If `BattleNet.log` still reports a missing `libmono-btls-shared.so`, copy that
library from your distro's `mono-core` package into
`<game dir>/Bin/Hearthstone_Data/MonoBleedingEdge/x86_64/` and launch with
`MONO_TLS_PROVIDER=btls`.

### Graphics freeze or glitches above Low

On both AMD and NVIDIA GPUs, some boards and hero skins can freeze the
display or break rendering with artifacts when graphics quality is Medium
or High ([#39](https://github.com/DawnMagnet/hearthstone-linux-gui/issues/39)).
The game process keeps running.

If this happens during a match, press **ESC**, open **Settings**, and set
**Graphics Quality** to **Low**. The picture recovers immediately in that
session; restarting the game is not required. Switching Graphics Quality
back to Medium or High in the same session can bring the glitch back.

The launcher's Game settings write `graphicsquality` to
`~/Library/Preferences/Blizzard/Hearthstone/options.txt` before launch, so
that change takes effect the next time the game starts. If the game is
already running, use the in-game Graphics Quality control, or restart
after saving the launcher setting. You can also set `graphicsquality=0` in
`options.txt` yourself. Those matches play normally at Low.

The launcher starts the official Unity player with the host OpenGL driver.
It does not rewrite board, portrait, or shader assets. A High-versus-Low
`Player.log` comparison is still needed before a launcher-side rendering
fix can be chosen.

`Player.log` often also contains
`ERROR: Shader Hidden/Universal Render Pipeline/DBufferClear shader is not
supported on this GPU`. The same line appears on setups where the game runs
normally, including NVIDIA systems, so treat it as a Unity 6 / URP log
message unless a High-versus-Low comparison shows otherwise.

### White or flickering window at launch

On some setups, including AMD integrated GPUs such as Rembrandt / Radeon
680M under Wayland, the game window can render solid white and flicker, or
stay black ([#13](https://github.com/DawnMagnet/hearthstone-linux-gui/issues/13)).
`Player.log` may include the `DBufferClear` line above; that line alone does
not identify the cause. Forcing a different renderer (`-force-glcore`,
`-force-vulkan`) does not help. On a hybrid laptop, enabling **Discrete
GPU** in the launcher may. Please attach `Player.log` and the launcher's
system information report if this still happens on a current release.

### Black screen or missing stub libraries

A black game window on v0.2.0 came from the Unity player looking up
CoreFoundation at a macOS path. That import is patched from v0.2.1 onward.
Upgrade to the [latest release](https://github.com/DawnMagnet/hearthstone-linux-gui/releases/latest),
click **Install / Update**, then click **Play**.

Install the full package (AppImage, DEB, RPM, Flatpak, or Nix). Running
only the extracted `hearthstone-linux-gui` binary leaves the stub libraries
behind, and **Install / Update** then fails with
`could not locate hearthstone-linux-gui stub libraries`
([#95](https://github.com/DawnMagnet/hearthstone-linux-gui/issues/95)).

Release builds default to INFO-level logging. Detailed diagnostic logs can be
enabled by developers with the standard `RUST_LOG` environment variable when
debugging locally.

## Translations

Interface texts live in `locales/<language>.toml` and are compiled into the
binary; English (`en.toml`) is the base and the fallback. Changing the
language in the gear menu updates the open window in place. To add a string
or a language, see [docs/i18n.md](docs/i18n.md). `cargo test` reports missing,
unknown or unused keys and placeholders that differ from the English catalog.

## Legal Notice

Hearthstone, Battle.net, Blizzard Entertainment, and related names, trademarks,
game assets, services, and other materials are owned by Blizzard Entertainment,
Inc. or its affiliates and licensors.

This project is an unofficial compatibility launcher. It is not produced,
published, sponsored, approved, endorsed, maintained, or supported by Blizzard
Entertainment, Battle.net, Microsoft, Activision Blizzard, or any of their
affiliates. No proprietary Hearthstone game assets are stored in this
repository or shipped in the launcher packages.

See [LEGAL.md](LEGAL.md) for the full legal information, project boundaries,
user responsibilities, and rights-holder request process.

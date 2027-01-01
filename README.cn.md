# 炉石传说 Linux 启动器（hearthstone-linux-gui）

<p align="center">
  <img src="docs/images/logo-animation.webp" alt="在酒馆柜台前玩牌的 Tux：启动器的动画标志" width="240">
</p>

<p align="center">
  <img src="docs/images/readme-hero.svg" alt="hearthstone-linux-gui 桌面启动器预览" width="920">
</p>

<p align="center">
  <a href="README.md">English README</a>
  ·
  <a href="README.de.md">Deutsch</a>
  ·
  <a href="https://github.com/DawnMagnet/hearthstone-linux-gui/releases/latest">最新发布版</a>
</p>

<p align="center">
  <img alt="Linux x86_64" src="https://img.shields.io/badge/Linux-x86__64-2f6f73?style=flat-square">
  <img alt="GTK4" src="https://img.shields.io/badge/GTK-4-4a86cf?style=flat-square">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-native-b94700?style=flat-square">
  <img alt="Packages" src="https://img.shields.io/badge/AppImage%20%7C%20DEB%20%7C%20RPM%20%7C%20Flatpak%20%7C%20Nix-ready-6750a4?style=flat-square">
</p>

**hearthstone-linux-gui** 是一个原生 GTK4 桌面管理器，用于在 Linux 上安装、更新、登录并启动炉石传说。本项目从原始
[`hearthstone-linux`](https://github.com/0xf4b1/hearthstone-linux)
项目迁移而来，但已经不再采用旧的脚本式使用方式，而是重构为一个可打包、可发布、可图形化使用的 Rust 桌面应用。

普通用户不需要任何命令行操作。下载安装包，用桌面环境打开，点击 **Install / Update**，点击 **Login**，最后点击 **Play** 即可。

## 从原项目迁移后的变化

原始 `hearthstone-linux` 证明了一个核心思路：炉石传说基于 Unity，官方游戏数据可以与 Unity Linux runtime
组合后在 Linux 上运行。本项目保留这个技术路线，但把使用方式升级为真正的桌面应用和标准发布包。

<p align="center">
  <img src="docs/images/readme-flow.svg" alt="从脚本流程迁移到 GTK4 桌面流程" width="860">
</p>

| 原始 `hearthstone-linux` | 当前项目 |
| --- | --- |
| 以脚本和手工步骤为主 | GTK4/libadwaita 原生桌面应用 |
| 依赖命令行流程 | 安装、登录、更新、启动全部按钮化 |
| 用户侧需要准备 Python/Bash 等环境 | 发布包自带运行环境，普通使用无需 Python 或 Bash 环境 |
| 依赖外部 `keg` 下载流程 | Rust 原生 NGDP 下载器，支持缓存和校验 |
| 不同发行版准备成本较高 | 同时提供 AppImage、DEB、RPM、Flatpak 和 Nix 原生包 |

## 核心特性

- **GameMode 与 MangoHud**：可选开关，在已安装时通过 `gamemoderun` 启动游戏并显示 MangoHud 浮层。
- **游戏设置编辑器**：在齿轮菜单中修改帧率上限、垂直同步和画质，或直接编辑 `options.txt` 与附加的 `client.config` 条目。
- **一键桌面体验**：安装、更新、登录、启动都在 GTK4 窗口中完成。
- **无需命令行操作**：发布版本面向图形化安装和日常使用。
- **无需 Python/Bash 运行环境**：启动器是原生 Rust 程序，并随发布包携带所需运行库。
- **跨 Linux 发行版**：面向 NixOS、Debian、Ubuntu、Fedora 以及其他 x86_64 Linux 桌面系统。
- **AppImage 便携包**：捆绑 GTK/runtime 层；glibc 与显卡驱动来自宿主（glibc ≥ 2.34）。
- **Nix 原生包**：Nix/NixOS 用户可以获得标准 Nix 包、桌面文件和启动器。
- **DEB/RPM 安装包**：适合通过发行版的软件中心或包管理器安装。
- **断点续传**：Unity runtime 下载中断后可以从未完成的部分继续。
- **缓存复用**：NGDP 游戏数据会被缓存并校验，减少重复下载。
- **不依赖 Steam**：AppImage 自带可移植 GTK 层（不含 glibc），游戏启动由项目自身 runtime 处理，不需要 `steam-run`。

## 发布包选择

<p align="center">
  <img src="docs/images/readme-packages.svg" alt="AppImage、DEB、RPM 和 Nix 发布包格式" width="860">
</p>

| 包格式 | 适合场景 | 用户体验 |
| --- | --- | --- |
| **AppImage** | glibc 2.34 及以上的任意 x86_64 Linux 桌面 | 下载后直接打开应用 |
| **DEB** | Debian、Ubuntu、Linux Mint、Pop!_OS 等系统 | 双击后通过图形化软件中心安装 |
| **RPM** | Fedora、RHEL 兼容系统以及 openSUSE 类工作流 | 双击后通过图形化软件中心安装 |
| **Nix** | NixOS 和 Nix 用户 | 原生 Nix 包输出，包含桌面文件和启动器 |
| **Flatpak** | 任何装了 Flatpak 的发行版，包括 Bazzite、Silverblue、SteamOS 等不可变系统，以及 glibc 低于 2.34 的老系统 | `flatpak install --user ./hearthstone-linux-gui-*-x86_64.flatpak` |

### 系统要求

AppImage 和原生包在「仍受支持、且自带 GTK 4 和 libadwaita 的最老发行版」——Enterprise Linux 9（glibc 2.34）上编译。Flatpak 在 GNOME 51 SDK 上构建，Nix 包由 flake 构建。

| | 最低要求 |
| --- | --- |
| CPU | x86_64 |
| glibc | **2.34**（RHEL/AlmaLinux/Rocky 9、Ubuntu 22.04、Debian 12、Fedora 35、openSUSE Leap 15.6/16 及更新版本） |
| GTK / libadwaita（DEB/RPM/Pacman） | 使用系统的 GTK 4.0、libadwaita 1.0、GLib 2.66 及以上 |
| GTK / libadwaita（AppImage） | 自带（GTK 4.12、libadwaita 1.4）；glibc、显卡驱动、字体和 X11/Wayland 用系统自己的 |
| Flatpak | 只需要 Flatpak；GNOME 51 运行时（自带 glibc 和 GTK）会自动从 Flathub 安装 |

NixOS 请使用下面的 Nix 包；AppImage 需要 `programs.nix-ld` 或 `appimage-run`。Ubuntu 20.04、Debian 11、RHEL 8 等系统没有 GTK 4，AppImage 和原生包无法在上面运行。Flatpak 可以：它自带 GNOME 51 运行时。

AppImage 和 DEB/RPM/Pacman 包来自同一次容器构建（`packaging/linux/Dockerfile`），Nix 包由 flake 构建。详见 [`docs/design/packaging-pipeline.md`](docs/design/packaging-pipeline.md) 与 [`packaging/README.md`](packaging/README.md)。

### 构建发布包

AppImage 和原生包在 **AlmaLinux 9**（glibc **2.34**）上编译——这是仍受支持、且自带 GTK 4 与 libadwaita 的最老发行版。更新的系统可以直接运行这些二进制。Flatpak 是单独的构建，见 [`packaging/README.md`](packaging/README.md)。

```sh
# deb + rpm + pacman + AppImage → dist/
packaging/appimage/build.sh

# 仅 AppImage
TARGET=appimage-out packaging/appimage/build.sh
```

AppImage 使用固定版本的 **linuxdeploy** / **appimagetool** / **type2-runtime** 组装：捆绑 EL9 的 GTK/libadwaita/GLib，**绝不**捆绑 glibc，也**不**导出 `LD_LIBRARY_PATH`（通过 `RUNPATH` 查找库）。deb/rpm/pacman 原生包链接系统 GTK。CI（`.github/workflows/packaging.yml`）会在 AlmaLinux 9、Ubuntu 22.04/24.04、Debian 12/13、Fedora、Arch、openSUSE Tumbleweed 上冒烟测试，并用隐藏的 `--print-child-env` 探测子进程是否泄漏了捆绑库路径。

## 普通用户如何安装

1. 打开
   [最新发布页面](https://github.com/DawnMagnet/hearthstone-linux-gui/releases/latest)。
2. 下载适合自己系统的安装包。
3. 用桌面环境打开：
   - AppImage：直接打开下载好的 AppImage。如果文件管理器提示权限问题，在文件属性里勾选“允许作为程序执行”。
   - DEB/RPM：双击安装包，用图形化软件中心安装。
   - Flatpak：`flatpak install --user ./hearthstone-linux-gui-*-x86_64.flatpak`
     （安装 GNOME 运行时所需的 Flathub 会自动加入），然后
     `flatpak run io.github.hearthstone_linux_gui`。游戏文件和设置位于
     `~/.var/app/io.github.hearthstone_linux_gui/`。
   - Nix/NixOS：通过你平时使用的 Nix 图形化或系统配置流程安装原生 Nix 包。
4. 从应用菜单启动 **Hearthstone Linux Launcher**。

应用打开后的正常流程是：

1. 选择**区服**和**游戏语言**。首次启动时会根据系统语言自动预选。
2. 点击 **Install / Update**。
3. 点击 **Login**，在浏览器里完成 Battle.net 登录。
4. 回到应用，点击 **Play**。

应用会把用户数据存放在标准 XDG 目录下。Unity runtime 下载中断后会自动断点续传，已经下载过的游戏数据会尽可能复用。

## Nix、NixOS 和 Home Manager

本仓库本身就是一个面向 `x86_64-linux` 的 flake。目前它暴露的是 package、app 和开发 shell 输出；暂时没有单独的
NixOS module 或 Home Manager module。因此在 NixOS / Home Manager 中使用时，直接把 package 输出加入系统或用户包列表即可。

从 GitHub 直接运行：

```sh
nix run github:DawnMagnet/hearthstone-linux-gui
```

在本地仓库构建：

```sh
nix build .#default
nix build .#runtime
```

当前可用的 flake 输出：

| 输出 | 用途 |
| --- | --- |
| `packages.x86_64-linux.default` | GTK 启动器的原生 Nix 包 |
| `packages.x86_64-linux.runtime` | 用于启动下载后的 Unity player 的 FHS runtime wrapper |
| `apps.x86_64-linux.default` | `nix run` 入口 |
| `devShells.x86_64-linux.default` | Rust/GTK 开发 shell |

在 NixOS flake 中，可以把仓库加入 `inputs`，然后通过 `environment.systemPackages` 安装：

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

在独立 Home Manager flake 中，可以加入 `home.packages`：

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

如果你是在 NixOS module 里使用 Home Manager，把同一个 package 表达式放进
`home-manager.users.<name>.home.packages` 即可。

## 工作原理

炉石传说通过暴雪的 NGDP 分发系统提供官方游戏数据。游戏本身基于 Unity；在整理平台文件布局后，可以使用 Unity
Linux player 运行这些官方游戏数据。

本启动器会自动完成这些步骤：

1. 根据选择的区服和语言下载官方炉石传说游戏数据。
2. 校验并缓存下载内容。
3. 将 macOS 风格的文件布局转换为 Linux 可运行布局。
4. 检测游戏需要的 Unity 版本，并安装对应的 Linux Unity player。
5. 安装兼容文件和游戏配置。
6. 注册登录回调处理器，并在本地保存加密后的登录 token。
7. 通过受控的 Linux runtime 环境启动游戏。

本仓库和发布包不包含任何炉石传说专有游戏文件。安装过程中，应用会从官方上游分发端点获取所需文件。

## HSReplay 收藏上传（可选）

默认关闭。在设置中开启 **启动后上传我的收藏**（或在配置文件中设置
`hsreplay_sync = true`）后，启动器会从运行中的游戏读取卡牌收藏并上传到
[HSReplay.net](https://hsreplay.net)，与 Windows 上的 Hearthstone Deck
Tracker 类似。

- **发送到 HSReplay.net 的内容**：暴雪账号 ID（hi/lo）和 BattleTag（用于
  关联账号）、卡牌收藏，以及在能明确读取时上传的奥术之尘余额。除此之外
  不读取也不发送任何内容。
- **登录**：首次使用时，浏览器会打开 HSReplay 的 OAuth 登录页。令牌保存在
  启动器的配置目录（`hsreplay-token.json`，权限 0600）。删除该文件即可退出
  登录。
- **如何读取游戏**：通过 `/proc/<pid>/mem`，不会向游戏写入，也不会注入代码。
  这需要 ptrace 权限，仅在 `kernel.yama.ptrace_scope` 为 `0` 或 `1` 且游戏由
  本启动器启动（直接启动或经由 `gamemoderun` 等包装器）时可用。设置为 `2`
  或 `3` 时，上传会以权限错误失败。
- **尽力而为**：内存布局固定写在代码中（x86_64 Linux 上的 Unity 6000.3），
  不会在运行时探测。游戏更新改变布局后，上传可能一直失败，直到启动器更新。
- **服务条款**：读取其他程序的内存处于暴雪服务条款的灰色地带。本项目为非
  官方项目，上传为自愿开启；请自行决定是否使用并承担风险。

## 状态与限制

- 当前目标架构：**x86_64 Linux**。
- 游戏客户端可以运行，但本项目是非官方项目。
- 游戏内商店可能会因为上游行为保持不可用。
- 请自行承担使用风险。本项目与 Blizzard Entertainment 没有关联，也未获得其认可。

## 常见问题

| 现象 | 建议 |
| --- | --- |
| 应用显示 **Login Required** | 再次点击 **Login** 并完成浏览器登录流程(见[浏览器登录](#浏览器登录))。 |
| `--write-token` 提示 token 格式无效 | 保留区域前缀和两个短横线(`XX-<32 位字符>-<账号 ID>`);账号 ID 的位数因账号而异。 |
| 游戏可以启动但无法登录 Battle.net,报 TLS 错误 | 见[滚动发行版上的证书问题](#滚动发行版上的证书问题)。 |
| 游戏窗口启动后白屏 / 闪烁 | 见[启动时白屏或闪烁](#启动时白屏或闪烁)。 |
| 中高画质下对局场地或英雄皮肤导致画面卡住 / 花屏 | 游戏仍在运行时,按 **ESC** → **设置** → **画质** → **低**,画面会立即恢复。启动器的游戏设置会写入 `options.txt`,在下次启动时生效。见[高于低画质时卡顿或花屏](#高于低画质时卡顿或花屏)。 |
| 点击开始后黑屏,或安装 / 更新提示找不到 stub 库 | 升级到最新版本并安装完整软件包。见[黑屏或缺少 stub 库](#黑屏或缺少-stub-库)。 |
| 安装过程中断 | 重新点击 **Install / Update**,断点续传和缓存会继续发挥作用。 |
| 更新后游戏无法启动 | 点击一次 **Install / Update**,修复 Unity/runtime 文件。 |
| 游戏立即退出并提示 `Unable to load mono library`(NixOS flake) | 更新 flake;FHS 环境现已包含内置 Mono 运行时所需的 `zlib`。 |
| 某些发行版上安装包打开后不能启动 | 优先尝试 AppImage（自带 GTK，glibc 用系统的）。 |

### 浏览器登录

点击 **Login** 后,启动器会把自身注册为系统里 `blizzard-hearthstone://` URL
scheme 的处理程序,并打开 Battle.net 登录页面。登录完成后,浏览器会重定向到
该 scheme,启动器自动写入登录令牌,无需手动复制粘贴。令牌加密保存在
`<游戏目录>/token`。

如果浏览器反而跳转到 `http://localhost:0/...` 并显示 `ERR_UNSAFE_PORT`
(Chrome)或 `NS_ERROR_PORT_ACCESS_NOT_ALLOWED`(Firefox),说明回调处理程序
没有注册成功,或者所用版本早于回调修复。此时可以手动完成登录:

1. 从被拦截的 URL 中复制 `ST=` 参数的值(`ST=` 之后、下一个 `&` 之前的内容)。
2. 执行:
   ```sh
   hearthstone-linux-gui --write-token 'US-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx-1234567'
   ```
   AppImage 版本为 `./hearthstone-linux-gui_*.AppImage --write-token '...'`。
   把整个失败的 URL 传给 `--auth-callback` 也可以。

合法的令牌格式为:两位区域前缀 + 短横线 + 32 位字母数字 + 短横线 + 数字账号
ID。如果命令仍然拒绝,请检查复制时是否丢失了区域前缀。


#### 可选的登录窗口

Blizzard 的炉石传说登录页面是为游戏内置浏览器设计的，因此在普通浏览器中文字难以看清。如果安装了独立程序 `hearthstone-linux-gui-login`，点击**登录**会在它自己的深色窗口中显示该页面，并直接交回登录令牌。窗口始终提供**在浏览器中打开**按钮，便于使用 Google 或 Apple 登录、密码管理器和安全密钥；如果程序缺失或出错，则照旧使用浏览器。

它位于 `login-helper/`，有自己的锁文件并需要 WebKitGTK 6，启动器及其安装包从不依赖它。发布的安装包（AppImage、`.deb`、`.rpm`）和 Flatpak **不**包含登录窗口；它需要单独构建和安装，没有它时 **登录** 会直接使用你的浏览器。启动器会先在自己的可执行文件旁查找它，然后在 `PATH` 中查找；开发构建可用 `HEARTHSTONE_LINUX_LOGIN_WINDOW` 指定其他路径。

```sh
cargo build --release --locked --manifest-path login-helper/Cargo.toml
install -Dm755 login-helper/target/release/hearthstone-linux-gui-login ~/.local/bin/
```

### 滚动发行版上的证书问题

如果游戏可以启动但无法登录 Battle.net,且
`~/.config/unity3d/Blizzard Entertainment/Hearthstone/Player.log` 或
`<游戏目录>/Logs/**/BattleNet.log` 中出现
`Curl error 35 ... UnityTls error code: 7` 或
`Ssl error ... CERTIFICATE_VERIFY_FAILED` / `ERROR_SDK_SOCKET_CLOSED (1901)`,
说明游戏找不到系统证书库。Unity 播放器硬编码了 Debian/RHEL 的 CA 证书路径,
在 openSUSE 等滚动发行版上并不存在。上游相关讨论:
[0xf4b1/hearthstone-linux#108](https://github.com/0xf4b1/hearthstone-linux/issues/108)。

在 openSUSE Tumbleweed 上:

```sh
# 1) 补齐 Unity 播放器期望的 CA 证书路径(只需一次,需要 root)
sudo ln -sf /var/lib/ca-certificates/ca-bundle.pem /etc/ssl/certs/ca-bundle.crt
sudo ln -sf /var/lib/ca-certificates/ca-bundle.pem /etc/ssl/certs/ca-certificates.crt

# 2) 把系统根证书导入 Mono 的用户信任库
#    (cert-sync 随发行版的 mono-core 包提供)
cert-sync --user /etc/ssl/certs/ca-bundle.crt
```

如果 `BattleNet.log` 仍然提示缺少 `libmono-btls-shared.so`,请从发行版的
`mono-core` 包中复制该库到
`<游戏目录>/Bin/Hearthstone_Data/MonoBleedingEdge/x86_64/`,并以
`MONO_TLS_PROVIDER=btls` 启动游戏。

### 高于低画质时卡顿或花屏

在 AMD 和 NVIDIA 显卡上,部分对局场地和英雄皮肤会在画质为中或高时导致画面
卡住或花屏
([#39](https://github.com/DawnMagnet/hearthstone-linux-gui/issues/39))。
游戏进程仍在运行,并不是进程死锁或崩溃。

若对局中出现这种情况,按 **ESC**,打开 **设置**,把 **画质** 设为 **低**。
画面会在当前对局中立即恢复,不必重新启动游戏。同一局里再把画质改回中或高,
花屏可能再次出现。

启动器的游戏设置会在启动前写入
`~/Library/Preferences/Blizzard/Hearthstone/options.txt` 中的
`graphicsquality`,因此这项修改在下次启动游戏时生效。若游戏已经在运行,
请改用游戏内的画质选项,或在保存启动器设置后重新启动游戏。也可以自行把
`options.txt` 中的 `graphicsquality` 设为 `0`。这些对局在低画质下可以正常进行。

启动器使用系统 OpenGL 驱动启动官方 Unity 播放器,不会改写场地、肖像或
shader 资源。要选定启动器侧的渲染修复,仍需要一份高画质与低画质对照的
`Player.log`。

`Player.log` 里还经常出现
`ERROR: Shader Hidden/Universal Render Pipeline/DBufferClear shader is not
supported on this GPU`。同一行也会出现在游戏运行正常的环境中,包括 NVIDIA
系统,因此在高/低画质对照证明之前,应把它视为 Unity 6 / URP 的日志信息。

### 启动时白屏或闪烁

在部分环境中,包括 Wayland 下的 AMD 集成显卡(例如 Rembrandt / Radeon
680M),游戏窗口可能白屏并持续闪烁,或一直保持黑屏
([#13](https://github.com/DawnMagnet/hearthstone-linux-gui/issues/13))。
`Player.log` 可能包含上面的 `DBufferClear` 行;仅凭这一行不能确定原因。
强制切换渲染后端(`-force-glcore`、`-force-vulkan`)无效。在双显卡笔记本上,
开启启动器中的 **独立显卡** 可能有效。若当前版本仍能复现,请附上
`Player.log` 和启动器的系统信息报告。

### 黑屏或缺少 stub 库

v0.2.0 上的黑屏来自 Unity 播放器按 macOS 路径查找 CoreFoundation。从
v0.2.1 起该导入已被改写。请升级到
[最新版本](https://github.com/DawnMagnet/hearthstone-linux-gui/releases/latest),
点击 **Install / Update**,再点击 **Play**。

请安装完整软件包(AppImage、DEB、RPM、Flatpak 或 Nix)。只运行解压出来的
`hearthstone-linux-gui` 二进制文件时,stub 库不会一起出现,
**Install / Update** 会失败并提示
`could not locate hearthstone-linux-gui stub libraries`
([#95](https://github.com/DawnMagnet/hearthstone-linux-gui/issues/95))。

发布版本默认只输出 INFO 级别及以上日志。开发者本地排障时，可以使用标准 `RUST_LOG` 环境变量开启更详细日志。

## 界面翻译

界面文本位于 `locales/<语言>.toml`，并在构建时编译进二进制文件；英文（`en.toml`）是基准语言和回退语言。目前提供英文、德文、法文和简体中文，启动器默认跟随系统语言，也可以在右上方的齿轮菜单中切换，当前窗口会就地更新，无需重启。添加字符串或新语言的步骤见
[docs/i18n.md](docs/i18n.md)。`cargo test`
会报告缺失、未知或未使用的键，以及与英文目录不一致的占位符。

## 法律说明

Hearthstone / 炉石传说、Battle.net、Blizzard Entertainment 及相关名称、商标、游戏资产、服务和其他材料，均归
Blizzard Entertainment, Inc. 或其关联方、许可方所有。

本项目是非官方兼容启动器，不由 Blizzard Entertainment、Battle.net、Microsoft、Activision Blizzard 或其任何关联方制作、发布、赞助、批准、认可、维护或支持。本仓库和启动器发布包不保存或分发任何炉石传说专有游戏资产。

完整法律信息、项目边界、用户责任和权利人请求流程见 [LEGAL.md](LEGAL.md)。

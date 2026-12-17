# hultra

A command-line installer and updater for Celeste mods on Linux.

---

## Table of Contents

- [Features](#features)
- [Prerequisites](#prerequisites)
- [Installation](#installation)
- [Usage](#usage)
- [Everest Management](#everest-management)
- [Shell Completions](#shell-completions)
- [Global Options](#global-options)
- [Download Options](#download-options)
- [Technical Details](#technical-details)
- [Motivation](#motivation)
- [Bug Reports](#bug-reports)
- [License](#license)
- [Acknowledgments](#acknowledgments)
- [Contact](#contact)

---

## Features

- **Seamless Mod Management**: Easily manage mods directly from the terminal.
- **Comprehensive Mod Listing**: View all installed mods along with their names and versions at a glance.
- **Blazingly Fast Update**: Update your installed mods more faster than in-game update.
- **Install Mods by URL**: Copy & paste the download URL to install the mod. All missing dependencies are resolved automatically.
- **Asynchronous Downloads**: Experience reduced total download times, lower memory usage, and faster checksum verifications for a smoother experience.
- **Everest Management**: Install or update Everest directly from the terminal.

---

## Prerequisites

- Linux (`x86_64`) is running
- Celeste is installed on Steam
- Everest is installed (or you can install it using this tool)

---

## Installation

1. Download the latest binary from the [release](https://github.com/pinpinroku/hultra/releases) page.
2. Make it executable and move it to a directory in your `PATH`:
```bash
chmod +x hultra
mv hultra ~/.local/bin/
```

> [!NOTE]
> * Prebuilt binaries are compiled in a modern Linux environment (around `glibc 2.44`). They may fail to start with a `GLIBC` version error on older distributions or LTS releases.
> * ARM64 and 32-bit architectures are not directly supported by the prebuilt binaries. Please build from source or try it via Nix on those environments.

### Using cargo

Ensure you have Rust (`rustc` and `cargo`) installed, then run:
```bash
cargo install --locked --git https://github.com/pinpinroku/hultra
```

This will automatically install the binary in `~/.cargo/bin/`, so you can use it immediately without hustle.

### Using Nix

> [!NOTE]
> Nix support is provided on a best-effort basis. While automated checks are running, maintainers do not actively maintain or manually update `flake.nix` and `flake.lock`, and cannot guarantee against Nix-specific issues. Contributions and PRs to keep the Nix setup up to date are welcome!

#### Try without installing

```bash
nix run github:pinpinroku/hultra -- --help
nix run github:pinpinroku/hultra -- list
```

#### Add to your profile

```bash
nix profile add github:pinpinroku/hultra
```

#### Add to your own flake

Add hultra as an input. Making it follow your nixpkgs is optional but avoids pulling in a second copy:

```nix
{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    hultra = {
      url = "github:pinpinroku/hultra";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };
}
```
Then use the package in your NixOS configuration:

```nix
{ pkgs, inputs, ... }:
{
  environment.systemPackages = [
    inputs.hultra.packages.${pkgs.stdenv.hostPlatform.system}.default
  ];
}
```

To use in home-manager replace "environment.systemPackages" with "home.packages"

#### Using the overlay

The flake also exports an overlay that adds hultra to pkgs. It builds hultra with your own nixpkgs, so no "follows" is needed.

```nix
{ pkgs, inputs, ... }:
{
  nixpkgs.overlays = [ inputs.hultra.overlays.default ];

  environment.systemPackages = [ pkgs.hultra ];
}
```

To use in home-manager replace "environment.systemPackages" with "home.packages"

### Build yourself

1. **Clone the Repository**:
   ```bash
   git clone https://github.com/pinpinroku/hultra.git
   cd hultra
   ```

2. **Build the Project** (requires [Rust](https://www.rust-lang.org/) installed):
   ```bash
   cargo build --release
   ```

3. **Run the CLI**:
   ```bash
   ./target/release/hultra
   ```
---

## Usage

- Show Help
```bash
hultra --help
```

- Run a Command
```bash
hultra [global_opts] [command] [options] [\<args...\>]
```

- List installed mods
```bash
hultra list
```
> The file name and mod name may differ. If so, it will be displayed in an informative way.

- Update installed mods
```bash
hultra update
```

- Install mods
```bash
# usage
hultra install URL [URL...]

# install a mod
hultra install https://gamebanana.com/mods/download/150453#FileInfo_1247390

# install multiple mods at once
hultra install https://gamebanana.com/mods/download/150453#FileInfo_1247390 https://gamebanana.com/mods/download/641987#FileInfo_1607057
```

Get the mod file URL in GameBanana:

1. Open the page of any mod you want to download in GameBanana.
2. In the Files section below the description, copy the link behind the `Manual Download` button.
3. Alternatively, click `Manual Download` and copy the URL of the page it takes you to.

You can also use various download URLs of GameBanana mirrors.

Allowed patterns:
- `https://celestemodupdater.0x0a.de/banana-mirror/<id>.zip`
- `https://celeste.weg.fan/api/v2/download/gamebanana-files/<id>`
- `https://banana-mirror-mods.celestemods.com/<id>.zip`
- `https://library.risingsunlight.dev/celeste/mods/<id>.zip`
- `https://gamebanana.com/mmdl/<id>`
- `https://gamebanana.com/mods/download/<gbid>#FileInfo_<id>`

You can get mirror URLs in [Banana Mirror Browser](https://maddie480.ovh/celeste/banana-mirror-browser) maintained by `maddie480`. Click the `Download` button, then in the pop-up that appears, right-click the `Download` button and copy the link.

> You can also specify a mix of multiple mirror URLs (domains). However, downloads will be prioritized according to the mirror specified by the `--mirror-priority` option. Regardless of which URL is used, all URLs are converted to the priority 1 URL before the download is executed.

## Everest Management

- Show Help
```bash
hultra everest --help
```

- List available Everest versions
```bash
hultra everest list [OPTIONS]
```

- Install Everest
```bash
hultra everest install [OPTIONS] <VERSION>
```

- Update Everest
```bash
hultra everest update [OPTIONS]
```

### Examples

- Install Everest for the first time
```bash
# Listing available versions first, then install it using database mirror option for faster fetching.
# NOTE: Details are only available for `dev` builds.
> hultra everest list -m
BRANCH     VERSION  COMMIT     DATE                 DETAILS
--------------------------------------------------------------------------------
dev        6746     23f5236    2026-12-06 08:02:15  [SilverDorian46] Implement `onlyX` for Lookout (#1197)
           6737     2f3e194    2026-12-03 06:35:25  [microlith57] make RegisterSidToTypeConnection public; and attribute stuff (#1182)
           6732     dfd6915    2026-12-02 01:20:39  [oatmealine] Fix an EntityData NRE in HexColor when Values == null
beta       6724     4c09050    2026-11-28 20:21:46  -
           6698     667adf2    2026-11-14 19:55:24  -
           6664     cac41cc    2026-10-31 21:38:11  -
stable     6722     667adf2    2026-11-28 20:15:21  -
           6696     254c5d9    2026-11-14 19:44:52  -
           6662     322fb9e    2026-10-31 21:28:30  -

# Install the latest stable version (or any other version you like).
> hultra everest install -m 6722
# Downloading Everest (ZIP file) from the source will take about 1 to 2 minutes depending on your environment.
# Then it starts installing while showing detailed logs of what it is doing.

# You can check your current installed version after successful installation.
> hultra everest version
6722
```

- Daily update check for Everest
```bash
> hultra everest update -m

# Combined with mods update
> hultra everest update -m && hultra update -m
```

## Shell Completions

You can generate shell completion scripts for bash, zsh, and fish using the `generate-completion` subcommand.

### Generate completions
```bash
# For Bash
$ hultra generate-completion bash > hultra.bash

# For Zsh
$ hultra generate-completion zsh > _hultra

# For Fish
$ hultra generate-completion fish > hultra.fish
```

### Installation
To enable completions, move the generated file to the appropriate directory or source it in your shell configuration.

**Bash**
```bash
$ hultra generate-completion bash | sudo tee /usr/share/bash-completion/completions/hultra
```

**Zsh**
```bash
# Create a directory for completions if it doesn't exist
$ mkdir -p ~/.zfunc
$ hultra generate-completion zsh > ~/.zfunc/_hultra

# Add the following to your .zshrc:
fpath+=~/.zfunc
autoload -U compinit && compinit
```

**Fish**
```fish
$ hultra generate-completion fish > ~/.config/fish/completions/hultra.fish
```

## Global Options

Options can be applied globally.

### `-d, --directory` \<DIR\>

The default game directory is set to the Steam game installation folder:

`~/.local/share/Steam/steamapps/common/Celeste/`

You can specify your custom game directory using `--directory`.
```bash
# Install the mod "SpeedrunTool" while specifying the game directory
hultra --directory ~/game/exokgames/celeste/ install "SpeedrunTool"
```
> The directory should have permissions of at least 0700.

## Download Options

Options can be used for commands: `install` and `update`.

### `-p, --mirror-priority` \<MIRROR\>

Mirror priority can be specified by a comma-separated list. Default is "otobot,risingsunlight,gb,jade,wegfan".

| name    | location                      |
|---------|-------------------------------|
| gb      | Default GameBanana Server     |
| jade    | Germany                       |
| wegfan  | China                         |
| otobot  | North America                 |
| risingsunlight | France                 |

If the download from the current server fails, the application will automatically fall back to the next server in the priority list to retry the download.

You can also restrict the fallback servers by providing a comma-separated list (e.g., \"otobot,jade\"), which will limit the retries to only those specified servers.

**Example**
```bash
hultra update -p jade,wegfan update
```

### `-m, --use-api-mirror`

Enable this option to fetch the database from a GitHub Pages mirror. This may result in substantially faster processing time for installation and updates, especially for users experiencing connectivity issues with the primary source.

### `-j, --jobs` \<NUM\>

Limit concurrent downloads by specifying number from 1 to 6. Default to 4.

> Caution: See [Technical Details](#technical-details) section below about RAM usage.
---

## Technical Details

**Memory Usage & Privacy**

By default, this tool buffers downloads in memory to ensure:
1. **Performance:** Avoiding slow I/O overhead on file systems, especially when `tmpfs` and `zram` are available.
2. **Security/Privacy:** Minimizing the trace of sensitive data on physical storage.

In the worst-case scenario (specific file combinations; especially audio files), memory usage can peak at ~2.2 GiB. If you want to keep memory usage low, please use the `--jobs 1` (or `-j 1`) flag to reduce the memory footprint.

### High-Impact Files (Examples)

The following mods contain large assets that significantly increase memory pressure:

- **Breeze Contest (Audio):** ~707 MB
- **The Celeste Parable:** ~523 MB
- **Spring Collab 2020 (Audio):** ~513 MB
- **Secret Santa Collab 2023 (Audio):** ~489 MB
- **Strawberry Jam (Audio):** 3 files, ~300 MB each
- **Secret Santa Collab 2024 (Audio):** 3 files, 450 MB + 350 MB (x2)

---

## Motivation

Everest and Olympus are excellent tools for managing Celeste mods. However, there are still some quality-of-life improvements that could be made:

- Olympus is unstable or completely non-functional on certain Linux distributions, particularly in **Wayland** environments.
- Download speed is slow in some regions.
  - CLI tools like `curl` or `wget` are sometimes faster than in-game downloads.
  - Cannot run auto updates on background.
  - Need to wait or entirely cancel the updates while opening the game.
- No options to *cancel*, *pause*, or *resume* downloads in the in-game mod menu when resolving missing dependencies.
- Lack of clarity about `dependencies` when uninstalling mods.

---

## Bug Reports

If you encounter any issues or bugs, please open an issue using the bug report template:

[Submit Bug Report](https://github.com/pinpinroku/hultra/issues/new?assignees=&labels=&template=bug_report.md&title=)

---

## License

This project is licensed under the [GPLv3 license](https://github.com/pinpinroku/hultra/blob/main/LICENSE).

---

## Acknowledgments

This project was made possible thanks to the [EverestUpdateCheckerServer](https://github.com/maddie480/EverestUpdateCheckerServer) hosted by [maddie480](https://github.com/maddie480). We're grateful for their work, which has been instrumental in the development of this project.

---

## Contact

For questions or support, reach out via email or open a discussion in the [Discussions tab](https://github.com/pinpinroku/hultra/discussions/new?category=q-a).

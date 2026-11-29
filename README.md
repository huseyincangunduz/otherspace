# OTHERSPACE

![Art: cyberhp_tv (edited)](docs/banner.png)

## Synopsis

**Otherspace** is a small command-line mod manager for **OMORI**, that is a surreal psychological horror RPG Maker game developed by OMOCAT. It lets you keep several independent mod setups side by side and switch between them with one command, without mods conflicting with each other.

OMORI loads all of its game data (and mods, via OneLoader) from the `www` folder inside the game directory. Otherspace lets you keep multiple copies of that folder, each one named `www_<something>` with its own set of mods, and turns `www` into a symlink that points to whichever setup you want to play.

```
OMORI/
├── www  ->  www_afterwards      <- symlink managed by Otherspace
├── www_initial                  <- your original www folder (created automatically)
├── www_afterwards               <- a copy of www with AFTERWARDS installed
└── www_turkce                   <- a copy of www with translation mods installed
```

> **Platform:** Linux and other Unix-like systems only (Steam Deck included), because Otherspace relies on Unix symlinks. Windows is not supported.

## Installation

You need a Rust toolchain ([rustup](https://rustup.rs/)).

```sh
git clone https://github.com/huseyincangunduz/otherspace.git
cd otherspace
cargo build --release
```

The binary will be at `target/release/otherspace`. You can copy it somewhere on your `PATH` (e.g. `~/.local/bin`) or run it directly.

## Setting up your mod folders

1. Find your OMORI game directory. On Steam for Linux it is usually:
   ```
   ~/.steam/steam/steamapps/common/OMORI
   ```
2. **Make a backup of the `www` folder first.**
3. For every mod setup you want, copy the `www` folder to a new folder whose name starts with `www_`:
   ```sh
   cp -r www www_afterwards
   ```
4. Install the mods for that setup into its `mods` folder (e.g. `www_afterwards/mods/`), as usual.

The first time you run `select`, Otherspace renames your original `www` folder to `www_initial` and replaces it with a symlink. From then on, `www_initial` is your unmodified (or originally modded) game, and you can switch back to it like any other setup.

## Usage

```
otherspace <subcommand> [target] [--directory <path>]
```

| Subcommand        | Description                                                  |
| ----------------- | ------------------------------------------------------------ |
| `help`            | Show the help message                                        |
| `list`            | List all `www_*` folders and the mods inside each one         |
| `select <name>`   | Point `www` to the folder `<name>`                           |

**`--directory <path>`** sets the OMORI game directory. If you leave it out, Otherspace uses the **current working directory**, so you can also just `cd` into the game folder and run commands from there.

When running from source, use `cargo run -- <subcommand> ...` instead of `otherspace <subcommand> ...`.

### List all `www` folders

```sh
otherspace list --directory ~/.steam/steam/steamapps/common/OMORI
```

```
🔪 OTHERSPACE 🎻 - OMORI Mod Manager
Listing folders...
www_orj
www_turkce
  - oneloader
  - WindowsScalingFix
  - SwethortFight
  - IncreasedLevelCap.zip
  - saveloadplus.zip
  - hikikonomore.zip
  - demotagva.zip
  - omoritr.zip
www_afterwards
  - oneloader
  - AFTERWARDS.zip
www_initial
  - oneloader
  - WindowsScalingFix
  - SwethortFight
  - IncreasedLevelCap.zip
  - saveloadplus.zip
  - hikikonomore.zip
  - demotagva.zip
  - betatextboxes.zip
  - BetaSprites.zip
www_dreamer <-- this directory has been selected 📸
  - thedreamer.zip
```

The currently active folder is highlighted and marked with 📸.

### Select a setup

```sh
cd ~/.steam/steam/steamapps/common/OMORI
otherspace select afterwards
```

```
🔪 OTHERSPACE 🎻 - OMORI Mod Manager
Target dir: /home/you/.steam/steam/steamapps/common/OMORI/www_afterwards
🍉 'www' now points to 'www_afterwards'
```

The `www_` prefix is optional: `select afterwards` and `select www_afterwards` do the same thing.

After that, launch OMORI from Steam as usual.

## Notes

- If both a real `www` folder **and** a `www_initial` folder exist, Otherspace stops instead of overwriting anything. Rename or remove one of them and try again.
- The symlink is relative (`www -> www_afterwards`), so moving the whole game directory does not break it.
- Steam's "Verify integrity of game files" may recreate a real `www` folder. If that happens, rename or remove it before switching setups again.

## License

MIT